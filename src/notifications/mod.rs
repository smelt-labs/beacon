use crate::db::models::{Monitor, MonitorStatus, Notification};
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
    pub fn from_monitor(monitor: &Monitor, status: MonitorStatus, msg: &str, ping_ms: Option<i64>) -> Self {
        Self {
            monitor_id: monitor.id,
            monitor_name: monitor.name.clone(),
            status,
            msg: msg.to_string(),
            time: chrono::Utc::now().to_rfc3339(),
            ping_ms,
            url: monitor.url.clone(),
        }
    }

    pub fn title(&self) -> String {
        let label = match self.status {
            MonitorStatus::Up => "UP",
            MonitorStatus::Down => "DOWN",
            MonitorStatus::Pending => "PENDING",
            MonitorStatus::Maintenance => "MAINTENANCE",
        };
        format!("[{}] {} is {}", if self.status == MonitorStatus::Up { "✅" } else { "🔴" }, self.monitor_name, label)
    }
}

pub async fn send_notification(notification: &Notification, payload: &NotificationPayload) -> anyhow::Result<()> {
    let config: serde_json::Value = serde_json::from_str(&notification.config).unwrap_or_else(|_| json!({}));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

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
                        "msg": payload.msg,
                        "ping": payload.ping_ms,
                    },
                    "monitor": {
                        "id": payload.monitor_id,
                        "name": payload.monitor_name,
                        "url": payload.url,
                    },
                    "msg": format!("{}: {}", payload.title(), payload.msg),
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
            let color = if payload.status == MonitorStatus::Up { 5763719 } else { 15548997 };
            let username = config["discordUsername"].as_str().unwrap_or("Beacon");
            let resp = client
                .post(url)
                .json(&json!({
                    "username": username,
                    "embeds": [{
                        "title": payload.title(),
                        "description": payload.msg,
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
            let text = format!("{}\n\n{}\nTime: {}", payload.title(), payload.msg, payload.time);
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
        "slack" => {
            let url = config["slackwebhookURL"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("Missing slackwebhookURL"))?;
            let resp = client
                .post(url)
                .json(&json!({
                    "text": format!("*{}*\n{}", payload.title(), payload.msg),
                }))
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("Slack returned HTTP {}", resp.status());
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
                    "message": payload.msg,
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
                .body(payload.msg.clone())
                .send()
                .await?;
            if !resp.status().is_success() {
                anyhow::bail!("ntfy returned HTTP {}", resp.status());
            }
        }
        other => {
            anyhow::bail!("Unsupported notification provider: {}", other);
        }
    }

    Ok(())
}
