pub mod dns;
pub mod docker;
pub mod http;
pub mod ping;
pub mod redis;
pub mod smtp;
pub mod tcp;
pub mod tls;
pub mod websocket;

use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub status: MonitorStatus,
    pub msg: String,
    pub ping_ms: Option<i64>,
}

#[async_trait]
pub trait MonitorExecutor: Send + Sync {
    async fn check(&self, monitor: &Monitor) -> CheckResult;
}

pub async fn execute_monitor(monitor: &Monitor) -> CheckResult {
    let mut result = match monitor.monitor_type.as_str() {
        "http" | "keyword" | "json-query" => http::HttpMonitor.check(monitor).await,
        "port" | "tcp" => tcp::TcpMonitor.check(monitor).await,
        "ping" => ping::PingMonitor.check(monitor).await,
        "dns" => dns::DnsMonitor.check(monitor).await,
        "websocket" | "websocket-upgrade" => websocket::WebSocketMonitor.check(monitor).await,
        "redis" => redis::RedisMonitor.check(monitor).await,
        "smtp" => smtp::SmtpMonitor.check(monitor).await,
        "docker" => docker::DockerMonitor.check(monitor).await,
        "push" => {
            // Passive monitor; scheduler checks staleness separately
            CheckResult {
                status: MonitorStatus::Pending,
                msg: "Waiting for push heartbeat".to_string(),
                ping_ms: None,
            }
        }
        "group" => CheckResult {
            status: MonitorStatus::Up,
            msg: "Group monitor".to_string(),
            ping_ms: None,
        },
        other => CheckResult {
            status: MonitorStatus::Down,
            msg: format!("Unsupported monitor type: {}", other),
            ping_ms: None,
        },
    };

    // Apply upside_down mode if enabled (except Pending/Maintenance)
    if monitor.upside_down != 0 {
        match result.status {
            MonitorStatus::Up => {
                result.status = MonitorStatus::Down;
                result.msg = format!("[Upside Down] {}", result.msg);
            }
            MonitorStatus::Down => {
                result.status = MonitorStatus::Up;
                result.msg = format!("[Upside Down] {}", result.msg);
            }
            _ => {}
        }
    }

    result
}
