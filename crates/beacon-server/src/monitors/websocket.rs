use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use futures_util::SinkExt;
use std::time::{Duration, Instant};
use tokio::time::timeout;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub struct WebSocketMonitor;

#[async_trait]
impl MonitorExecutor for WebSocketMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(url) = monitor.url.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "WebSocket URL (ws:// or wss://) is required".to_string(),
                ping_ms: None,
            };
        };

        let dur = Duration::from_secs(monitor.timeout_secs.max(1) as u64);
        let start = Instant::now();

        match timeout(dur, connect_async(url)).await {
            Ok(Ok((mut ws_stream, resp))) => {
                let ping_ms = start.elapsed().as_millis() as i64;
                let _ = ws_stream.send(Message::Ping(vec![1, 2, 3].into())).await;
                let _ = ws_stream.close(None).await;
                CheckResult {
                    status: MonitorStatus::Up,
                    msg: format!("WebSocket connected (HTTP {})", resp.status()),
                    ping_ms: Some(ping_ms),
                }
            }
            Ok(Err(e)) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("WebSocket connection failed: {}", e),
                ping_ms: None,
            },
            Err(_) => CheckResult {
                status: MonitorStatus::Down,
                msg: "WebSocket connection timed out".to_string(),
                ping_ms: None,
            },
        }
    }
}
