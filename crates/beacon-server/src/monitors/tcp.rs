use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub struct TcpMonitor;

#[async_trait]
impl MonitorExecutor for TcpMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(host) = monitor.hostname.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "Hostname is required".to_string(),
                ping_ms: None,
            };
        };
        let port = monitor.port.unwrap_or(80);
        let addr = format!("{}:{}", host, port);
        let dur = Duration::from_secs(monitor.timeout_secs.max(1) as u64);

        let start = Instant::now();
        match timeout(dur, TcpStream::connect(&addr)).await {
            Ok(Ok(_stream)) => {
                let ping_ms = start.elapsed().as_millis() as i64;
                CheckResult {
                    status: MonitorStatus::Up,
                    msg: format!("TCP connection to {} succeeded", addr),
                    ping_ms: Some(ping_ms),
                }
            }
            Ok(Err(e)) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("TCP connection to {} failed: {}", addr, e),
                ping_ms: None,
            },
            Err(_) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("TCP connection to {} timed out", addr),
                ping_ms: None,
            },
        }
    }
}
