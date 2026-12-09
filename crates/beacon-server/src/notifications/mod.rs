use crate::db::models::{Monitor, MonitorStatus, Notification};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPayload {
    pub monitor_id: i64,
    pub monitor_name: String,
    pub status: MonitorStatus,
    pub msg: String,
    pub time: String,
    pub ping_ms: Option<i64>,
    pub url: Option<String>,
}

impl NotificationPayload {
    pub fn from_monitor(
        monitor: &Monitor,
        status: MonitorStatus,
        msg: &str,
        ping_ms: Option<i64>,
    ) -> Self {
        Self {
            monitor_id: monitor.id,
            monitor_name: monitor.name.clone(),
            status,
            msg: msg.to_string(),
            time: chrono::Utc::now().to_rfc3339(),
            ping_ms,
            url: monitor.url.clone().or_else(|| monitor.hostname.clone()),
        }
    }

    pub fn status_label(&self) -> &'static str {
        match self.status {
            MonitorStatus::Up => "UP",
            MonitorStatus::Down => "DOWN",
            MonitorStatus::Pending => "PENDING",
            MonitorStatus::Maintenance => "MAINTENANCE",
        }
    }

    pub fn title(&self) -> String {
        let icon = if self.status == MonitorStatus::Up {
            "✅"
        } else {
            "🔴"
        };
        format!("[{}] {} is {}", icon, self.monitor_name, self.status_label())
    }

    pub fn render_message(&self, config: &serde_json::Value) -> String {
        if let Some(tpl) = config["customMessage"].as_str() {
            let trimmed = tpl.trim();
            if !trimmed.is_empty() {
                return trimmed
                    .replace("{{status}}", self.status_label())
                    .replace("{{name}}", &self.monitor_name)
                    .replace("{{msg}}", &self.msg)
                    .replace(
                        "{{ping}}",
                        &self
                            .ping_ms
                            .map(|p| format!("{}ms", p))
                            .unwrap_or_else(|| "N/A".to_string()),
                    )
                    .replace("{{url}}", self.url.as_deref().unwrap_or(""))
                    .replace("{{time}}", &self.time);
            }
        }
        self.msg.clone()
    }
}

pub async fn send_notification(
    notification: &Notification,
    payload: &NotificationPayload,
) -> anyhow::Result<()> {
    let config: serde_json::Value =
        serde_json::from_str(&notification.config).unwrap_or_else(|_| json!({}));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;
    let body_msg = payload.render_message(&config);

    match notification.notification_type.as_str() {
        "webhook" => {
            let url = config["webhookURL"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing webhookURL"))?;
            let resp = client
                .post(url)
                .json(&json!({
                    "heartbeat": {
                        "monitorID": payload.monitor_id,
                        "status": payload.status as i64,
                        "time": payload.time,
                        "msg": body_msg,
                        "ping": payload.ping_ms,
                    },
                    "monitor": {
                        "id": payload.monitor_id,
                        "name": payload.monitor_name,
                        "url": payload.url,
                    },
                    "msg": format!("{}: {}", payload.title(), body_msg),
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Webhook returned HTTP {}", resp.status());
            }
        }
        "discord" => {
            let url = config["discordWebhookUrl"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing discordWebhookUrl"))?;
            let color = if payload.status == MonitorStatus::Up {
                5763719
            } else {
                15548997
            };
            let username = config["discordUsername"].as_str().unwrap_or("Beacon");
            let resp = client
                .post(url)
                .json(&json!({
                    "username": username,
                    "embeds": [{
                        "title": payload.title(),
                        "description": body_msg,
                        "color": color,
                        "timestamp": payload.time,
                        "fields": [
                            { "name": "Monitor", "value": payload.monitor_name, "inline": true },
                            { "name": "Ping", "value": payload.ping_ms.map(|p| format!("{} ms", p)).unwrap_or_else(|| "N/A".to_string()), "inline": true }
                        ]
                    }]
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Discord returned HTTP {}", resp.status());
            }
        }
        "telegram" => {
            let token = config["telegramBotToken"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing telegramBotToken"))?;
            let chat_id = config["telegramChatID"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing telegramChatID"))?;
            let api_url = format!("https://api.telegram.org/bot{}/sendMessage", token);
            let text = format!("{}\n\n{}\nTime: {}", payload.title(), body_msg, payload.time);
            let resp = client
                .post(&api_url)
                .json(&json!({
                    "chat_id": chat_id,
                    "text": text,
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Telegram returned HTTP {}", resp.status());
            }
        }
        "slack" | "mattermost" => {
            let url = config["slackwebhookURL"]
                .as_str()
                .or_else(|| config["mattermostWebhookUrl"].as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing webhook URL"))?;
            let resp = client
                .post(url)
                .json(&json!({
                    "text": format!("*{}*\n{}", payload.title(), body_msg),
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("{} returned HTTP {}", notification.notification_type, resp.status());
            }
        }
        "gotify" => {
            let server_url = config["gotifyserverurl"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing gotifyserverurl"))?
                .trim_end_matches('/');
            let token = config["gotifyapplicationToken"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing gotifyapplicationToken"))?;
            let priority = config["gotifyPriority"].as_i64().unwrap_or(8);
            let resp = client
                .post(format!("{}/message?token={}", server_url, token))
                .json(&json!({
                    "title": payload.title(),
                    "message": body_msg,
                    "priority": priority,
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Gotify returned HTTP {}", resp.status());
            }
        }
        "ntfy" => {
            let server_url = config["ntfyserverurl"]
                .as_str()
                .unwrap_or("https://ntfy.sh")
                .trim_end_matches('/');
            let topic = config["ntfytopic"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing ntfytopic"))?;
            let resp = client
                .post(format!("{}/{}", server_url, topic))
                .header("Title", payload.title())
                .body(body_msg)
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("ntfy returned HTTP {}", resp.status());
            }
        }
        "pushover" => {
            let user = config["pushoveruserkey"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing pushoveruserkey"))?;
            let token = config["pushoverapptoken"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing pushoverapptoken"))?;
            let resp = client
                .post("https://api.pushover.net/1/messages.json")
                .json(&json!({
                    "token": token,
                    "user": user,
                    "title": payload.title(),
                    "message": body_msg,
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Pushover returned HTTP {}", resp.status());
            }
        }
        "pagerduty" => {
            let routing_key = config["pagerdutyIntegrationKey"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing pagerdutyIntegrationKey"))?;
            let event_action = if payload.status == MonitorStatus::Up {
                "resolve"
            } else {
                "trigger"
            };
            let resp = client
                .post("https://events.pagerduty.com/v2/enqueue")
                .json(&json!({
                    "routing_key": routing_key,
                    "event_action": event_action,
                    "dedup_key": format!("beacon-monitor-{}", payload.monitor_id),
                    "payload": {
                        "summary": format!("{}: {}", payload.title(), body_msg),
                        "source": payload.monitor_name,
                        "severity": if payload.status == MonitorStatus::Up { "info" } else { "critical" },
                    }
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("PagerDuty returned HTTP {}", resp.status());
            }
        }
        "opsgenie" => {
            let api_key = config["opsgenieApiKey"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing opsgenieApiKey"))?;
            let region = config["opsgenieRegion"].as_str().unwrap_or("us");
            let base = if region == "eu" {
                "https://api.eu.opsgenie.com"
            } else {
                "https://api.opsgenie.com"
            };
            let resp = client
                .post(format!("{}/v2/alerts", base))
                .header("Authorization", format!("GenieKey {}", api_key))
                .json(&json!({
                    "message": payload.title(),
                    "description": body_msg,
                    "alias": format!("beacon-monitor-{}", payload.monitor_id),
                    "priority": if payload.status == MonitorStatus::Up { "P5" } else { "P1" },
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Opsgenie returned HTTP {}", resp.status());
            }
        }
        "teams" => {
            let url = config["webhookUrl"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing Microsoft Teams webhookUrl"))?;
            let theme_color = if payload.status == MonitorStatus::Up {
                "10B981"
            } else {
                "EF4444"
            };
            let resp = client
                .post(url)
                .json(&json!({
                    "@type": "MessageCard",
                    "@context": "http://schema.org/extensions",
                    "themeColor": theme_color,
                    "summary": payload.title(),
                    "sections": [{
                        "activityTitle": payload.title(),
                        "text": body_msg,
                    }]
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Teams returned HTTP {}", resp.status());
            }
        }
        "matrix" => {
            let homeserver = config["homeserverUrl"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing homeserverUrl"))?
                .trim_end_matches('/');
            let room_id = config["internalRoomId"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing internalRoomId"))?;
            let access_token = config["accessToken"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing accessToken"))?;
            let txn_id = uuid::Uuid::new_v4().to_string();
            let url = format!(
                "{}/_matrix/client/v3/rooms/{}/send/m.room.message/{}",
                homeserver, room_id, txn_id
            );
            let resp = client
                .put(&url)
                .bearer_auth(access_token)
                .json(&json!({
                    "msgtype": "m.text",
                    "body": format!("{}\n{}", payload.title(), body_msg),
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Matrix returned HTTP {}", resp.status());
            }
        }
        "smtp" => {
            let host = config["smtpHost"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing smtpHost"))?;
            let port = config["smtpPort"].as_u64().unwrap_or(587) as u16;
            let from = config["smtpFrom"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing smtpFrom"))?;
            let to = config["smtpTo"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing smtpTo"))?;
            let username = config["smtpUsername"].as_str().unwrap_or("");
            let password = config["smtpPassword"].as_str().unwrap_or("");

            let email = Message::builder()
                .from(from.parse()?)
                .to(to.parse()?)
                .subject(payload.title())
                .body(format!("{}\n\nTime: {}", body_msg, payload.time))?;

            let mut builder = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)?.port(port);
            if !username.is_empty() {
                builder = builder.credentials(Credentials::new(
                    username.to_string(),
                    password.to_string(),
                ));
            }
            let mailer = builder.build();
            mailer.send(email).await?;
        }
        other => {
            anyhow::bail!("Unsupported notification provider: {}", other);
        }
    }

    Ok(())
}
