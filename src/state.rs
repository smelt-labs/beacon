use crate::config::Config;
use crate::db::models::Heartbeat;
use crate::engine::MonitorScheduler;
use serde::Serialize;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", content = "data")]
pub enum WsEvent {
    #[serde(rename = "heartbeat")]
    Heartbeat(Heartbeat),
    #[serde(rename = "monitor_updated")]
    MonitorUpdated { monitor_id: i64 },
    #[serde(rename = "monitor_deleted")]
    MonitorDeleted { monitor_id: i64 },
}

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: Config,
    pub tx: broadcast::Sender<WsEvent>,
    pub scheduler: Arc<MonitorScheduler>,
}
