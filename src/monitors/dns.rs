use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use std::time::{Duration, Instant};

pub struct DnsMonitor;

#[async_trait]
impl MonitorExecutor for DnsMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(host) = monitor.hostname.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "Hostname is required".to_string(),
                ping_ms: None,
            };
        };

        let record_type = monitor.dns_resolve_type.as_deref().unwrap_or("A");
        let resolver_ip = monitor.dns_resolve_server.as_deref().unwrap_or("1.1.1.1");

        // Use DNS-over-HTTPS (Cloudflare/Google) or fallback to system lookup_host
        let doh_url = if resolver_ip == "8.8.8.8" || resolver_ip == "8.8.4.4" {
            format!("https://dns.google/resolve?name={}&type={}", host, record_type)
        } else {
            format!(
                "https://cloudflare-dns.com/dns-query?name={}&type={}",
                host, record_type
            )
        };

        let client = match reqwest::Client::builder()
            .timeout(Duration::from_secs(monitor.timeout_secs.max(1) as u64))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                return CheckResult {
                    status: MonitorStatus::Down,
                    msg: format!("DNS client error: {}", e),
                    ping_ms: None,
                };
            }
        };

        let start = Instant::now();
        match client
            .get(&doh_url)
            .header("Accept", "application/dns-json")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                let ping_ms = start.elapsed().as_millis() as i64;
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    let status_code = json.get("Status").and_then(|v| v.as_i64()).unwrap_or(-1);
                    let answers = json
                        .get("Answer")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    if status_code == 0 && answers > 0 {
                        let first = json["Answer"][0]["data"]
                            .as_str()
                            .unwrap_or("resolved");
                        return CheckResult {
                            status: MonitorStatus::Up,
                            msg: format!("DNS {} {} -> {} ({} records)", record_type, host, first, answers),
                            ping_ms: Some(ping_ms),
                        };
                    } else {
                        return CheckResult {
                            status: MonitorStatus::Down,
                            msg: format!("DNS {} {} returned status {} ({} answers)", record_type, host, status_code, answers),
                            ping_ms: Some(ping_ms),
                        };
                    }
                }
                CheckResult {
                    status: MonitorStatus::Down,
                    msg: "Invalid DNS JSON response".to_string(),
                    ping_ms: Some(ping_ms),
                }
            }
            Ok(resp) => CheckResult {
                status: MonitorStatus::Down,
                msg: format!("DNS query HTTP {}", resp.status()),
                ping_ms: None,
            },
            Err(_) => {
                // Fallback to system lookup_host for A/AAAA
                let addr = format!("{}:80", host);
                let res = match tokio::net::lookup_host(&addr).await {
                    Ok(mut iter) => {
                        let ping_ms = start.elapsed().as_millis() as i64;
                        if let Some(first) = iter.next() {
                            CheckResult {
                                status: MonitorStatus::Up,
                                msg: format!("System DNS {} -> {}", host, first.ip()),
                                ping_ms: Some(ping_ms),
                            }
                        } else {
                            CheckResult {
                                status: MonitorStatus::Down,
                                msg: format!("System DNS {} returned no records", host),
                                ping_ms: Some(ping_ms),
                            }
                        }
                    }
                    Err(e) => CheckResult {
                        status: MonitorStatus::Down,
                        msg: format!("DNS lookup failed: {}", e),
                        ping_ms: None,
                    },
                };
                res
            }
        }
    }
}
