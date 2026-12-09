use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub struct SmtpMonitor;

#[async_trait]
impl MonitorExecutor for SmtpMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(host) = monitor.hostname.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "Hostname is required".to_string(),
                ping_ms: None,
            };
        };
        let port = monitor.port.unwrap_or(25);
        let addr = format!("{}:{}", host, port);
        let dur = Duration::from_secs(monitor.timeout_secs.max(1) as u64);

        let start = Instant::now();
        let res = timeout(dur, async {
            let mut stream = TcpStream::connect(&addr).await?;
            let mut buf = [0u8; 512];
            let n = stream.read(&mut buf).await?;
            let banner = String::from_utf8_lossy(&buf[..n]).trim().to_string();
            if !banner.starts_with("220") {
                anyhow::bail!("Unexpected SMTP greeting: {}", banner);
            }
            let _ = stream.write_all(b"QUIT\r\n").await;
            Ok::<_, anyhow::Error>(banner)
        })
        .await;

        match res {
            Ok(Ok(banner)) => CheckResult {
                status: MonitorStatus::Up,
                msg: format!("SMTP {}: {}", addr, banner),
                ping_ms: Some(start.elapsed().as_millis() as i64),
            },
            Ok(Err(e)) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("SMTP {} failed: {}", addr, e),
                ping_ms: None,
            },
            Err(_) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("SMTP {} timed out", addr),
                ping_ms: None,
            },
        }
    }
}
