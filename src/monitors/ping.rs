use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::time::timeout;

pub struct PingMonitor;

#[async_trait]
impl MonitorExecutor for PingMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(host) = monitor.hostname.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "Hostname is required".to_string(),
                ping_ms: None,
            };
        };

        let timeout_secs = monitor.timeout_secs.clamp(1, 30);
        let packet_size = monitor.packet_size.unwrap_or(56).clamp(8, 1400);

        let start = Instant::now();
        let cmd_fut = Command::new("ping")
            .arg("-c")
            .arg("1")
            .arg("-W")
            .arg(timeout_secs.to_string())
            .arg("-s")
            .arg(packet_size.to_string())
            .arg(host)
            .output();

        match timeout(Duration::from_secs((timeout_secs + 2) as u64), cmd_fut).await {
            Ok(Ok(output)) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let parsed_ms = parse_ping_time(&stdout).unwrap_or_else(|| start.elapsed().as_millis() as i64);
                CheckResult {
                    status: MonitorStatus::Up,
                    msg: format!("Ping {} OK ({} ms)", host, parsed_ms),
                    ping_ms: Some(parsed_ms),
                }
            }
            Ok(Ok(output)) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                CheckResult {
                    status: MonitorStatus::Down,
                    msg: format!(
                        "Ping {} failed: {} {}",
                        host,
                        stderr.trim(),
                        stdout.lines().last().unwrap_or("")
                    )
                    .trim()
                    .to_string(),
                    ping_ms: None,
                }
            }
            Ok(Err(e)) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("Failed to execute ping: {}", e),
                ping_ms: None,
            },
            Err(_) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("Ping {} timed out", host),
                ping_ms: None,
            },
        }
    }
}

fn parse_ping_time(stdout: &str) -> Option<i64> {
    for part in stdout.split_whitespace() {
        if let Some(val) = part.strip_prefix("time=") {
            if let Ok(f) = val.parse::<f64>() {
                return Some(f.round() as i64);
            }
        }
    }
    None
}
