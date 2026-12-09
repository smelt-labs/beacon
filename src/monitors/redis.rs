use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub struct RedisMonitor;

#[async_trait]
impl MonitorExecutor for RedisMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(host) = monitor.hostname.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "Hostname is required".to_string(),
                ping_ms: None,
            };
        };
        let port = monitor.port.unwrap_or(6379);
        let addr = format!("{}:{}", host, port);
        let dur = Duration::from_secs(monitor.timeout_secs.max(1) as u64);

        let extra: serde_json::Value =
            serde_json::from_str(&monitor.extra_config).unwrap_or_default();
        let password = extra["redis_password"].as_str().unwrap_or("");

        let start = Instant::now();
        let res = timeout(dur, async {
            let mut stream = TcpStream::connect(&addr).await?;
            if !password.is_empty() {
                let auth_cmd = format!(
                    "*2\r\n$4\r\nAUTH\r\n${}\r\n{}\r\n",
                    password.len(),
                    password
                );
                stream.write_all(auth_cmd.as_bytes()).await?;
                let mut buf = [0u8; 256];
                let n = stream.read(&mut buf).await?;
                let reply = String::from_utf8_lossy(&buf[..n]);
                if !reply.starts_with("+OK") {
                    anyhow::bail!("Redis AUTH failed: {}", reply.trim());
                }
            }

            stream.write_all(b"*1\r\n$4\r\nPING\r\n").await?;
            let mut buf = [0u8; 128];
            let n = stream.read(&mut buf).await?;
            let reply = String::from_utf8_lossy(&buf[..n]);
            if reply.starts_with("+PONG") {
                Ok::<_, anyhow::Error>(())
            } else {
                anyhow::bail!("Unexpected Redis response: {}", reply.trim());
            }
        })
        .await;

        match res {
            Ok(Ok(())) => CheckResult {
                status: MonitorStatus::Up,
                msg: format!("Redis {} -> +PONG", addr),
                ping_ms: Some(start.elapsed().as_millis() as i64),
            },
            Ok(Err(e)) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("Redis {} failed: {}", addr, e),
                ping_ms: None,
            },
            Err(_) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("Redis {} timed out", addr),
                ping_ms: None,
            },
        }
    }
}
