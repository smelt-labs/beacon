use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub active: i64,
    pub timezone: String,
    #[serde(skip_serializing)]
    pub twofa_secret: Option<String>,
    pub twofa_status: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i64)]
pub enum MonitorStatus {
    Down = 0,
    Up = 1,
    Pending = 2,
    Maintenance = 3,
}

impl From<i64> for MonitorStatus {
    fn from(v: i64) -> Self {
        match v {
            1 => MonitorStatus::Up,
            2 => MonitorStatus::Pending,
            3 => MonitorStatus::Maintenance,
            _ => MonitorStatus::Down,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Monitor {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    pub monitor_type: String,
    pub active: i64,
    pub interval_secs: i64,
    pub retry_interval_secs: i64,
    pub resend_interval: i64,
    pub max_retries: i64,
    pub timeout_secs: i64,
    pub upside_down: i64,
    pub parent_id: Option<i64>,
    pub proxy_id: Option<i64>,
    pub docker_host_id: Option<i64>,

    pub url: Option<String>,
    pub method: String,
    pub headers: Option<String>,
    pub body: Option<String>,
    pub body_encoding: Option<String>,
    pub accepted_status_codes: String,
    pub max_redirects: i64,
    pub ignore_tls: i64,
    pub keyword: Option<String>,
    pub invert_keyword: i64,
    pub json_path: Option<String>,
    pub expected_value: Option<String>,
    pub auth_method: Option<String>,
    pub basic_auth_user: Option<String>,
    pub basic_auth_pass: Option<String>,
    pub expiry_notification: i64,

    pub hostname: Option<String>,
    pub port: Option<i64>,
    pub dns_resolve_type: Option<String>,
    pub dns_resolve_server: Option<String>,
    pub packet_size: Option<i64>,
    pub push_token: Option<String>,

    pub extra_config: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Heartbeat {
    pub id: i64,
    pub monitor_id: i64,
    pub status: i64,
    pub time: String,
    pub msg: String,
    pub ping: Option<i64>,
    pub important: i64,
    pub duration: i64,
    pub retries: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Notification {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    pub notification_type: String,
    pub config: String,
    pub is_default: i64,
    pub active: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MonitorTagView {
    pub tag_id: i64,
    pub name: String,
    pub color: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StatusPage {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub theme: String,
    pub published: i64,
    pub show_tags: i64,
    pub show_powered_by: i64,
    pub custom_css: Option<String>,
    pub footer_text: Option<String>,
    pub auto_refresh_interval: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StatusPageGroup {
    pub id: i64,
    pub status_page_id: i64,
    pub name: String,
    pub weight: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Incident {
    pub id: i64,
    pub status_page_id: i64,
    pub title: String,
    pub content: String,
    pub style: String,
    pub pin: i64,
    pub active: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Maintenance {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub description: String,
    pub strategy: String,
    pub active: i64,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub cron: Option<String>,
    pub duration: Option<i64>,
    pub timezone: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ApiKey {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip_serializing)]
    pub key_hash: String,
    pub key_prefix: String,
    pub active: i64,
    pub expires_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Proxy {
    pub id: i64,
    pub user_id: i64,
    pub protocol: String,
    pub host: String,
    pub port: i64,
    pub auth: i64,
    pub username: Option<String>,
    #[serde(skip_serializing)]
    pub password: Option<String>,
    pub active: i64,
    pub is_default: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StatPoint {
    pub timestamp: String,
    pub up: i64,
    pub down: i64,
    pub ping_sum: i64,
    pub ping_count: i64,
    pub ping_min: Option<i64>,
    pub ping_max: Option<i64>,
}
