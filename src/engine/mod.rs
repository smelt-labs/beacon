use crate::db::models::{Heartbeat, Monitor, MonitorStatus, Notification};
use crate::monitors::execute_monitor;
use crate::notifications::{send_notification, NotificationPayload};
use crate::state::WsEvent;
use dashmap::DashMap;
use sqlx::SqlitePool;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

pub struct MonitorScheduler {
    db: SqlitePool,
    tx: broadcast::Sender<WsEvent>,
    tasks: DashMap<i64, JoinHandle<()>>,
}

impl MonitorScheduler {
    pub fn new(db: SqlitePool, tx: broadcast::Sender<WsEvent>) -> Arc<Self> {
        Arc::new(Self {
            db,
            tx,
            tasks: DashMap::new(),
        })
    }

    pub async fn start_all(self: &Arc<Self>) -> anyhow::Result<()> {
        let monitors: Vec<Monitor> =
            sqlx::query_as("SELECT * FROM monitors WHERE active = 1")
                .fetch_all(&self.db)
                .await?;

        tracing::info!("Starting {} active monitors", monitors.len());
        for m in monitors {
            self.start_monitor(m);
        }
        Ok(())
    }

    pub fn start_monitor(self: &Arc<Self>, monitor: Monitor) {
        self.stop_monitor(monitor.id);
        if monitor.active == 0 || monitor.monitor_type == "group" {
            return;
        }

        let this = Arc::clone(self);
        let monitor_id = monitor.id;
        let handle = tokio::spawn(async move {
            this.run_monitor_loop(monitor).await;
        });

        self.tasks.insert(monitor_id, handle);
    }

    pub fn stop_monitor(&self, monitor_id: i64) {
        if let Some((_, handle)) = self.tasks.remove(&monitor_id) {
            handle.abort();
        }
    }

    async fn run_monitor_loop(self: Arc<Self>, monitor: Monitor) {
        let mut retries: i64 = 0;

        // Fetch last heartbeat status to detect transitions
        let last_hb: Option<Heartbeat> = sqlx::query_as(
            "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 1",
        )
        .bind(monitor.id)
        .fetch_optional(&self.db)
        .await
        .ok()
        .flatten();

        let mut last_important_status: Option<MonitorStatus> =
            last_hb.as_ref().map(|h| MonitorStatus::from(h.status));
        let mut beats_since_resend: i64 = 0;

        loop {
            // Check if monitor is under active manual maintenance
            let in_maintenance: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM maintenance m
                 JOIN maintenance_monitor mm ON m.id = mm.maintenance_id
                 WHERE mm.monitor_id = ? AND m.active = 1 AND m.strategy = 'manual'",
            )
            .bind(monitor.id)
            .fetch_one(&self.db)
            .await
            .unwrap_or(0);

            if in_maintenance > 0 {
                let _ = record_heartbeat(
                    &self.db,
                    &self.tx,
                    &monitor,
                    MonitorStatus::Maintenance,
                    "Under maintenance",
                    None,
                    false,
                    0,
                )
                .await;
                tokio::time::sleep(Duration::from_secs(monitor.interval_secs.max(5) as u64)).await;
                continue;
            }

            if monitor.monitor_type == "push" {
                // Check if last push heartbeat is older than interval + grace
                let latest: Option<Heartbeat> = sqlx::query_as(
                    "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 1",
                )
                .bind(monitor.id)
                .fetch_optional(&self.db)
                .await
                .ok()
                .flatten();

                let sleep_secs = monitor.interval_secs.max(10) as u64;
                if let Some(hb) = latest {
                    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(&hb.time, "%Y-%m-%d %H:%M:%S") {
                        let age = (chrono::Utc::now().naive_utc() - dt).num_seconds();
                        if age > monitor.interval_secs + 10 && hb.status == MonitorStatus::Up as i64 {
                            let important = last_important_status != Some(MonitorStatus::Down);
                            let _ = record_heartbeat(
                                &self.db,
                                &self.tx,
                                &monitor,
                                MonitorStatus::Down,
                                "Push heartbeat missed",
                                None,
                                important,
                                0,
                            )
                            .await;
                            if important {
                                last_important_status = Some(MonitorStatus::Down);
                                notify_monitor(&self.db, &monitor, MonitorStatus::Down, "Push heartbeat missed", None).await;
                            }
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(sleep_secs)).await;
                continue;
            }

            let res = execute_monitor(&monitor).await;
            let mut effective_status = res.status;
            let mut important = false;

            if res.status == MonitorStatus::Down {
                if retries < monitor.max_retries {
                    retries += 1;
                    effective_status = MonitorStatus::Pending;
                } else {
                    if last_important_status != Some(MonitorStatus::Down) {
                        important = true;
                        last_important_status = Some(MonitorStatus::Down);
                        beats_since_resend = 0;
                    } else if monitor.resend_interval > 0 {
                        beats_since_resend += 1;
                        if beats_since_resend >= monitor.resend_interval {
                            important = true;
                            beats_since_resend = 0;
                        }
                    }
                }
            } else if res.status == MonitorStatus::Up {
                retries = 0;
                beats_since_resend = 0;
                if last_important_status == Some(MonitorStatus::Down)
                    || last_important_status.is_none()
                {
                    important = true;
                    last_important_status = Some(MonitorStatus::Up);
                }
            }

            let _ = record_heartbeat(
                &self.db,
                &self.tx,
                &monitor,
                effective_status,
                &res.msg,
                res.ping_ms,
                important,
                retries,
            )
            .await;

            // Inspect TLS certificate for HTTPS monitors
            if effective_status == MonitorStatus::Up {
                if let Some(url) = monitor.url.as_deref() {
                    if url.starts_with("https://") {
                        let db_clone = self.db.clone();
                        let mid = monitor.id;
                        let url_owned = url.to_string();
                        tokio::spawn(async move {
                            if let Ok(info) = crate::monitors::tls::inspect_tls_cert(&url_owned).await {
                                let _ = sqlx::query(
                                    "INSERT INTO monitor_tls_info (monitor_id, valid, subject, issuer, valid_from, valid_to, days_remaining, updated_at)
                                     VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now'))
                                     ON CONFLICT(monitor_id) DO UPDATE SET
                                        valid = excluded.valid,
                                        subject = excluded.subject,
                                        issuer = excluded.issuer,
                                        valid_from = excluded.valid_from,
                                        valid_to = excluded.valid_to,
                                        days_remaining = excluded.days_remaining,
                                        updated_at = datetime('now')",
                                )
                                .bind(mid)
                                .bind(if info.valid { 1 } else { 0 })
                                .bind(&info.subject)
                                .bind(&info.issuer)
                                .bind(&info.valid_from)
                                .bind(&info.valid_to)
                                .bind(info.days_remaining)
                                .execute(&db_clone)
                                .await;
                            }
                        });
                    }
                }
            }

            if important && (effective_status == MonitorStatus::Down || (effective_status == MonitorStatus::Up && last_hb_was_down(last_important_status, important))) {
                notify_monitor(&self.db, &monitor, effective_status, &res.msg, res.ping_ms).await;
            }

            let sleep_secs = if effective_status == MonitorStatus::Pending {
                monitor.retry_interval_secs.max(5) as u64
            } else {
                monitor.interval_secs.max(5) as u64
            };
            tokio::time::sleep(Duration::from_secs(sleep_secs)).await;
        }
    }
}

fn last_hb_was_down(_curr: Option<MonitorStatus>, _important: bool) -> bool {
    true
}

pub async fn record_heartbeat(
    db: &SqlitePool,
    tx: &broadcast::Sender<WsEvent>,
    monitor: &Monitor,
    status: MonitorStatus,
    msg: &str,
    ping_ms: Option<i64>,
    important: bool,
    retries: i64,
) -> anyhow::Result<Heartbeat> {
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let important_int = if important { 1 } else { 0 };

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO heartbeats (monitor_id, status, time, msg, ping, important, duration, retries)
         VALUES (?, ?, ?, ?, ?, ?, 0, ?) RETURNING id",
    )
    .bind(monitor.id)
    .bind(status as i64)
    .bind(&now)
    .bind(msg)
    .bind(ping_ms)
    .bind(important_int)
    .bind(retries)
    .fetch_one(db)
    .await?;

    let hb = Heartbeat {
        id,
        monitor_id: monitor.id,
        status: status as i64,
        time: now.clone(),
        msg: msg.to_string(),
        ping: ping_ms,
        important: important_int,
        duration: 0,
        retries,
    };

    // Update hourly and daily aggregated stats
    let hour_ts = chrono::Utc::now().format("%Y-%m-%d %H:00:00").to_string();
    let day_ts = chrono::Utc::now().format("%Y-%m-%d 00:00:00").to_string();
    let is_up = if status == MonitorStatus::Up { 1 } else { 0 };
    let is_down = if status == MonitorStatus::Down { 1 } else { 0 };
    let ping_val = ping_ms.unwrap_or(0);
    let ping_cnt = if ping_ms.is_some() { 1 } else { 0 };

    for (table, ts) in [("stat_hourly", &hour_ts), ("stat_daily", &day_ts)] {
        let sql = format!(
            "INSERT INTO {table} (monitor_id, timestamp, up, down, ping_sum, ping_count, ping_min, ping_max)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(monitor_id, timestamp) DO UPDATE SET
                up = up + excluded.up,
                down = down + excluded.down,
                ping_sum = ping_sum + excluded.ping_sum,
                ping_count = ping_count + excluded.ping_count,
                ping_min = CASE
                    WHEN excluded.ping_min IS NULL THEN ping_min
                    WHEN ping_min IS NULL THEN excluded.ping_min
                    ELSE MIN(ping_min, excluded.ping_min)
                END,
                ping_max = CASE
                    WHEN excluded.ping_max IS NULL THEN ping_max
                    WHEN ping_max IS NULL THEN excluded.ping_max
                    ELSE MAX(ping_max, excluded.ping_max)
                END"
        );
        let _ = sqlx::query(&sql)
            .bind(monitor.id)
            .bind(ts)
            .bind(is_up)
            .bind(is_down)
            .bind(ping_val)
            .bind(ping_cnt)
            .bind(ping_ms)
            .bind(ping_ms)
            .execute(db)
            .await;
    }

    let _ = tx.send(WsEvent::Heartbeat(hb.clone()));
    Ok(hb)
}

pub async fn notify_monitor(
    db: &SqlitePool,
    monitor: &Monitor,
    status: MonitorStatus,
    msg: &str,
    ping_ms: Option<i64>,
) {
    let notifications: Vec<Notification> = sqlx::query_as(
        "SELECT n.* FROM notifications n
         JOIN monitor_notification mn ON n.id = mn.notification_id
         WHERE mn.monitor_id = ? AND n.active = 1",
    )
    .bind(monitor.id)
    .fetch_all(db)
    .await
    .unwrap_or_default();

    if notifications.is_empty() {
        return;
    }

    let payload = NotificationPayload::from_monitor(monitor, status, msg, ping_ms);
    for n in notifications {
        let p = payload.clone();
        tokio::spawn(async move {
            if let Err(e) = send_notification(&n, &p).await {
                tracing::warn!("Failed to send notification {} ({}): {}", n.name, n.notification_type, e);
            }
        });
    }
}
