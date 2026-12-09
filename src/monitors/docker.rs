use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::time::timeout;

pub struct DockerMonitor;

#[async_trait]
impl MonitorExecutor for DockerMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let extra: serde_json::Value =
            serde_json::from_str(&monitor.extra_config).unwrap_or_default();
        let container = extra["docker_container"]
            .as_str()
            .or(monitor.hostname.as_deref())
            .unwrap_or("");
        if container.is_empty() {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "Docker container name or ID is required".to_string(),
                ping_ms: None,
            };
        }

        let socket_path = extra["docker_socket"]
            .as_str()
            .unwrap_or("/var/run/docker.sock");
        let dur = Duration::from_secs(monitor.timeout_secs.max(1) as u64);
        let start = Instant::now();

        let res = timeout(dur, async {
            let mut stream = UnixStream::connect(socket_path).await?;
            let req = format!(
                "GET /containers/{}/json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                container
            );
            stream.write_all(req.as_bytes()).await?;
            let mut resp = Vec::new();
            stream.read_to_end(&mut resp).await?;
            let text = String::from_utf8_lossy(&resp);
            let (_, body) = text
                .split_once("\r\n\r\n")
                .ok_or_else(|| anyhow::anyhow!("Invalid HTTP response from Docker socket"))?;
            let json: serde_json::Value = serde_json::from_str(body)?;
            if let Some(err_msg) = json["message"].as_str() {
                anyhow::bail!("{}", err_msg);
            }
            let running = json["State"]["Running"].as_bool().unwrap_or(false);
            let status_str = json["State"]["Status"].as_str().unwrap_or("unknown");
            Ok::<_, anyhow::Error>((running, status_str.to_string()))
        })
        .await;

        match res {
            Ok(Ok((true, status_str))) => CheckResult {
                status: MonitorStatus::Up,
                msg: format!("Container '{}' is {}", container, status_str),
                ping_ms: Some(start.elapsed().as_millis() as i64),
            },
            Ok(Ok((false, status_str))) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("Container '{}' is {}", container, status_str),
                ping_ms: Some(start.elapsed().as_millis() as i64),
            },
            Ok(Err(e)) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("Docker check failed: {}", e),
                ping_ms: None,
            },
            Err(_) => CheckResult {
                status: MonitorStatus::Down,
                msg: "Docker check timed out".to_string(),
                ping_ms: None,
            },
        }
    }
}
