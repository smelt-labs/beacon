use crate::api::auth::AuthUser;
use crate::db::models::{Heartbeat, Monitor, MonitorTagView};
use crate::error::{AppError, AppResult};
use crate::state::{AppState, WsEvent};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, sqlx::FromRow)]
pub struct TlsInfoView {
    pub valid: i64,
    pub subject: Option<String>,
    pub issuer: Option<String>,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub days_remaining: Option<i64>,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct MonitorView {
    #[serde(flatten)]
    pub monitor: Monitor,
    pub heartbeats: Vec<Heartbeat>,
    pub uptime_24h: f64,
    pub uptime_30d: f64,
    pub avg_ping: Option<f64>,
    pub tags: Vec<MonitorTagView>,
    pub notification_ids: Vec<i64>,
    pub tls_info: Option<TlsInfoView>,
}

#[derive(Deserialize)]
pub struct MonitorInput {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type", default = "default_type")]
    pub monitor_type: String,
    pub active: Option<bool>,
    pub interval_secs: Option<i64>,
    pub retry_interval_secs: Option<i64>,
    pub resend_interval: Option<i64>,
    pub max_retries: Option<i64>,
    pub timeout_secs: Option<i64>,
    pub upside_down: Option<bool>,
    pub parent_id: Option<i64>,

    pub url: Option<String>,
    pub method: Option<String>,
    pub headers: Option<String>,
    pub body: Option<String>,
    pub accepted_status_codes: Option<Vec<String>>,
    pub max_redirects: Option<i64>,
    pub ignore_tls: Option<bool>,
    pub keyword: Option<String>,
    pub invert_keyword: Option<bool>,
    pub json_path: Option<String>,
    pub expected_value: Option<String>,
    pub auth_method: Option<String>,
    pub basic_auth_user: Option<String>,
    pub basic_auth_pass: Option<String>,

    pub hostname: Option<String>,
    pub port: Option<i64>,
    pub dns_resolve_type: Option<String>,
    pub dns_resolve_server: Option<String>,
    pub packet_size: Option<i64>,
    pub extra_config: Option<serde_json::Value>,

    pub notification_ids: Option<Vec<i64>>,
    pub tag_ids: Option<Vec<i64>>,
}

fn default_type() -> String {
    "http".to_string()
}

#[derive(Deserialize)]
pub struct HeartbeatQuery {
    pub limit: Option<i64>,
}

pub async fn list_monitors(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let monitors: Vec<Monitor> =
        sqlx::query_as("SELECT * FROM monitors WHERE user_id = ? ORDER BY id ASC")
            .bind(auth.id)
            .fetch_all(&state.db)
            .await?;

    let mut views = Vec::with_capacity(monitors.len());
    for m in monitors {
        views.push(build_monitor_view(&state, m).await?);
    }

    Ok(Json(json!({ "ok": true, "monitors": views })))
}

pub async fn get_monitor(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let monitor: Monitor =
        sqlx::query_as("SELECT * FROM monitors WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(auth.id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Monitor not found".to_string()))?;

    let view = build_monitor_view(&state, monitor).await?;
    Ok(Json(json!({ "ok": true, "monitor": view })))
}

pub async fn create_monitor(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<MonitorInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() {
        return Err(AppError::BadRequest("Monitor name is required".to_string()));
    }

    let push_token = if input.monitor_type == "push" {
        Some(uuid::Uuid::new_v4().to_string().replace('-', ""))
    } else {
        None
    };

    let accepted_json = serde_json::to_string(
        &input
            .accepted_status_codes
            .unwrap_or_else(|| vec!["200-299".to_string()]),
    )
    .unwrap_or_else(|_| "[\"200-299\"]".to_string());

    let active = if input.active.unwrap_or(true) { 1 } else { 0 };
    let upside_down = if input.upside_down.unwrap_or(false) { 1 } else { 0 };
    let ignore_tls = if input.ignore_tls.unwrap_or(false) { 1 } else { 0 };
    let invert_keyword = if input.invert_keyword.unwrap_or(false) { 1 } else { 0 };

    let extra_json = input
        .extra_config
        .map(|v| serde_json::to_string(&v).unwrap_or_else(|_| "{}".to_string()))
        .unwrap_or_else(|| "{}".to_string());

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO monitors (
            user_id, name, description, type, active, interval_secs, retry_interval_secs,
            resend_interval, max_retries, timeout_secs, upside_down, parent_id,
            url, method, headers, body, accepted_status_codes, max_redirects, ignore_tls,
            keyword, invert_keyword, json_path, expected_value, auth_method, basic_auth_user, basic_auth_pass,
            hostname, port, dns_resolve_type, dns_resolve_server, packet_size, push_token, extra_config
        ) VALUES (
            ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
        ) RETURNING id",
    )
    .bind(auth.id)
    .bind(input.name.trim())
    .bind(&input.description)
    .bind(&input.monitor_type)
    .bind(active)
    .bind(input.interval_secs.unwrap_or(60).max(5))
    .bind(input.retry_interval_secs.unwrap_or(60).max(5))
    .bind(input.resend_interval.unwrap_or(0).max(0))
    .bind(input.max_retries.unwrap_or(0).max(0))
    .bind(input.timeout_secs.unwrap_or(48).clamp(1, 300))
    .bind(upside_down)
    .bind(input.parent_id)
    .bind(&input.url)
    .bind(input.method.unwrap_or_else(|| "GET".to_string()))
    .bind(&input.headers)
    .bind(&input.body)
    .bind(&accepted_json)
    .bind(input.max_redirects.unwrap_or(10))
    .bind(ignore_tls)
    .bind(&input.keyword)
    .bind(invert_keyword)
    .bind(&input.json_path)
    .bind(&input.expected_value)
    .bind(&input.auth_method)
    .bind(&input.basic_auth_user)
    .bind(&input.basic_auth_pass)
    .bind(&input.hostname)
    .bind(input.port)
    .bind(input.dns_resolve_type.or_else(|| Some("A".to_string())))
    .bind(input.dns_resolve_server.or_else(|| Some("1.1.1.1".to_string())))
    .bind(input.packet_size.or(Some(56)))
    .bind(&push_token)
    .bind(&extra_json)
    .fetch_one(&state.db)
    .await?;

    if let Some(notif_ids) = input.notification_ids {
        for nid in notif_ids {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO monitor_notification (monitor_id, notification_id) VALUES (?, ?)",
            )
            .bind(id)
            .bind(nid)
            .execute(&state.db)
            .await;
        }
    }

    if let Some(tag_ids) = input.tag_ids {
        for tid in tag_ids {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO monitor_tag (monitor_id, tag_id, value) VALUES (?, ?, '')",
            )
            .bind(id)
            .bind(tid)
            .execute(&state.db)
            .await;
        }
    }

    let monitor: Monitor = sqlx::query_as("SELECT * FROM monitors WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    if monitor.active != 0 {
        state.scheduler.start_monitor(monitor.clone());
    }
    let _ = state.tx.send(WsEvent::MonitorUpdated { monitor_id: id });

    let view = build_monitor_view(&state, monitor).await?;
    Ok(Json(json!({ "ok": true, "monitor": view })))
}

pub async fn update_monitor(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<MonitorInput>,
) -> AppResult<Json<serde_json::Value>> {
    let existing: Monitor =
        sqlx::query_as("SELECT * FROM monitors WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(auth.id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Monitor not found".to_string()))?;

    let accepted_json = input
        .accepted_status_codes
        .map(|v| serde_json::to_string(&v).unwrap_or_else(|_| "[\"200-299\"]".to_string()))
        .unwrap_or(existing.accepted_status_codes);

    let active = input.active.map(|b| if b { 1 } else { 0 }).unwrap_or(existing.active);
    let upside_down = input.upside_down.map(|b| if b { 1 } else { 0 }).unwrap_or(existing.upside_down);
    let ignore_tls = input.ignore_tls.map(|b| if b { 1 } else { 0 }).unwrap_or(existing.ignore_tls);
    let invert_keyword = input.invert_keyword.map(|b| if b { 1 } else { 0 }).unwrap_or(existing.invert_keyword);

    let extra_json = input
        .extra_config
        .map(|v| serde_json::to_string(&v).unwrap_or_else(|_| "{}".to_string()))
        .unwrap_or(existing.extra_config);

    sqlx::query(
        "UPDATE monitors SET
            name = ?, description = ?, type = ?, active = ?,
            interval_secs = ?, retry_interval_secs = ?, resend_interval = ?, max_retries = ?,
            timeout_secs = ?, upside_down = ?, parent_id = ?,
            url = ?, method = ?, headers = ?, body = ?, accepted_status_codes = ?,
            max_redirects = ?, ignore_tls = ?, keyword = ?, invert_keyword = ?,
            json_path = ?, expected_value = ?, auth_method = ?, basic_auth_user = ?, basic_auth_pass = ?,
            hostname = ?, port = ?, dns_resolve_type = ?, dns_resolve_server = ?, packet_size = ?,
            extra_config = ?, updated_at = datetime('now')
         WHERE id = ? AND user_id = ?",
    )
    .bind(input.name.trim())
    .bind(&input.description)
    .bind(&input.monitor_type)
    .bind(active)
    .bind(input.interval_secs.unwrap_or(existing.interval_secs).max(5))
    .bind(input.retry_interval_secs.unwrap_or(existing.retry_interval_secs).max(5))
    .bind(input.resend_interval.unwrap_or(existing.resend_interval).max(0))
    .bind(input.max_retries.unwrap_or(existing.max_retries).max(0))
    .bind(input.timeout_secs.unwrap_or(existing.timeout_secs).clamp(1, 300))
    .bind(upside_down)
    .bind(input.parent_id)
    .bind(&input.url)
    .bind(input.method.unwrap_or(existing.method))
    .bind(&input.headers)
    .bind(&input.body)
    .bind(&accepted_json)
    .bind(input.max_redirects.unwrap_or(existing.max_redirects))
    .bind(ignore_tls)
    .bind(&input.keyword)
    .bind(invert_keyword)
    .bind(&input.json_path)
    .bind(&input.expected_value)
    .bind(&input.auth_method)
    .bind(&input.basic_auth_user)
    .bind(&input.basic_auth_pass)
    .bind(&input.hostname)
    .bind(input.port)
    .bind(input.dns_resolve_type.or(existing.dns_resolve_type))
    .bind(input.dns_resolve_server.or(existing.dns_resolve_server))
    .bind(input.packet_size.or(existing.packet_size))
    .bind(&extra_json)
    .bind(id)
    .bind(auth.id)
    .execute(&state.db)
    .await?;

    if let Some(notif_ids) = input.notification_ids {
        sqlx::query("DELETE FROM monitor_notification WHERE monitor_id = ?")
            .bind(id)
            .execute(&state.db)
            .await?;
        for nid in notif_ids {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO monitor_notification (monitor_id, notification_id) VALUES (?, ?)",
            )
            .bind(id)
            .bind(nid)
            .execute(&state.db)
            .await;
        }
    }

    if let Some(tag_ids) = input.tag_ids {
        sqlx::query("DELETE FROM monitor_tag WHERE monitor_id = ?")
            .bind(id)
            .execute(&state.db)
            .await?;
        for tid in tag_ids {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO monitor_tag (monitor_id, tag_id, value) VALUES (?, ?, '')",
            )
            .bind(id)
            .bind(tid)
            .execute(&state.db)
            .await;
        }
    }

    let monitor: Monitor = sqlx::query_as("SELECT * FROM monitors WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    if monitor.active != 0 {
        state.scheduler.start_monitor(monitor.clone());
    } else {
        state.scheduler.stop_monitor(id);
    }
    let _ = state.tx.send(WsEvent::MonitorUpdated { monitor_id: id });

    let view = build_monitor_view(&state, monitor).await?;
    Ok(Json(json!({ "ok": true, "monitor": view })))
}

pub async fn delete_monitor(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("DELETE FROM monitors WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Monitor not found".to_string()));
    }

    state.scheduler.stop_monitor(id);
    let _ = state.tx.send(WsEvent::MonitorDeleted { monitor_id: id });

    Ok(Json(json!({ "ok": true })))
}

pub async fn pause_monitor(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("UPDATE monitors SET active = 0, updated_at = datetime('now') WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Monitor not found".to_string()));
    }
    state.scheduler.stop_monitor(id);
    let _ = state.tx.send(WsEvent::MonitorUpdated { monitor_id: id });
    Ok(Json(json!({ "ok": true })))
}

pub async fn resume_monitor(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("UPDATE monitors SET active = 1, updated_at = datetime('now') WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Monitor not found".to_string()));
    }
    let monitor: Monitor = sqlx::query_as("SELECT * FROM monitors WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;
    state.scheduler.start_monitor(monitor);
    let _ = state.tx.send(WsEvent::MonitorUpdated { monitor_id: id });
    Ok(Json(json!({ "ok": true })))
}

pub async fn get_heartbeats(
    auth: AuthUser,
    Path(id): Path<i64>,
    Query(q): Query<HeartbeatQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM monitors WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;
    if exists == 0 {
        return Err(AppError::NotFound("Monitor not found".to_string()));
    }

    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let mut beats: Vec<Heartbeat> = sqlx::query_as(
        "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT ?",
    )
    .bind(id)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;
    beats.reverse();

    Ok(Json(json!({ "ok": true, "heartbeats": beats })))
}

pub async fn get_monitor_stats(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM monitors WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;
    if exists == 0 {
        return Err(AppError::NotFound("Monitor not found".to_string()));
    }

    let mut hourly: Vec<crate::db::models::StatPoint> = sqlx::query_as(
        "SELECT timestamp, up, down, ping_sum, ping_count, ping_min, ping_max
         FROM stat_hourly WHERE monitor_id = ? ORDER BY timestamp DESC LIMIT 24",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    hourly.reverse();

    let mut daily: Vec<crate::db::models::StatPoint> = sqlx::query_as(
        "SELECT timestamp, up, down, ping_sum, ping_count, ping_min, ping_max
         FROM stat_daily WHERE monitor_id = ? ORDER BY timestamp DESC LIMIT 30",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    daily.reverse();

    Ok(Json(json!({ "ok": true, "hourly": hourly, "daily": daily })))
}

pub async fn build_monitor_view(state: &AppState, monitor: Monitor) -> AppResult<MonitorView> {
    let mut heartbeats: Vec<Heartbeat> = sqlx::query_as(
        "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 50",
    )
    .bind(monitor.id)
    .fetch_all(&state.db)
    .await?;
    heartbeats.reverse();

    let uptime_24h = calc_uptime(&state.db, monitor.id, "-24 hours").await;
    let uptime_30d = calc_uptime(&state.db, monitor.id, "-30 days").await;

    let avg_ping: Option<f64> = sqlx::query_scalar(
        "SELECT AVG(ping) FROM heartbeats WHERE monitor_id = ? AND ping IS NOT NULL AND time >= datetime('now', '-24 hours')",
    )
    .bind(monitor.id)
    .fetch_one(&state.db)
    .await
    .unwrap_or(None);

    let tags: Vec<MonitorTagView> = sqlx::query_as(
        "SELECT t.id as tag_id, t.name, t.color, mt.value
         FROM monitor_tag mt JOIN tags t ON mt.tag_id = t.id
         WHERE mt.monitor_id = ?",
    )
    .bind(monitor.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let notification_ids: Vec<i64> = sqlx::query_scalar(
        "SELECT notification_id FROM monitor_notification WHERE monitor_id = ?",
    )
    .bind(monitor.id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let tls_info: Option<TlsInfoView> = sqlx::query_as(
        "SELECT valid, subject, issuer, valid_from, valid_to, days_remaining, updated_at
         FROM monitor_tls_info WHERE monitor_id = ?",
    )
    .bind(monitor.id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    Ok(MonitorView {
        monitor,
        heartbeats,
        uptime_24h,
        uptime_30d,
        avg_ping,
        tags,
        notification_ids,
        tls_info,
    })
}

pub async fn calc_uptime(db: &sqlx::SqlitePool, monitor_id: i64, window: &str) -> f64 {
    let row: (i64, i64) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(CASE WHEN status = 1 THEN 1 ELSE 0 END), 0),
            COUNT(*)
         FROM heartbeats
         WHERE monitor_id = ? AND status IN (0, 1) AND time >= datetime('now', ?)",
    )
    .bind(monitor_id)
    .bind(window)
    .fetch_one(db)
    .await
    .unwrap_or((0, 0));

    if row.1 == 0 {
        100.0
    } else {
        ((row.0 as f64 / row.1 as f64) * 10000.0).round() / 100.0
    }
}
