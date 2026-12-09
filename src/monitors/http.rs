use super::{CheckResult, MonitorExecutor};
use crate::db::models::{Monitor, MonitorStatus};
use async_trait::async_trait;
use reqwest::{header::HeaderMap, header::HeaderName, header::HeaderValue, Method};
use std::str::FromStr;
use std::time::{Duration, Instant};

pub struct HttpMonitor;

#[async_trait]
impl MonitorExecutor for HttpMonitor {
    async fn check(&self, monitor: &Monitor) -> CheckResult {
        let Some(url) = monitor.url.as_deref() else {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: "URL is required".to_string(),
                ping_ms: None,
            };
        };

        let timeout = Duration::from_secs(monitor.timeout_secs.max(1) as u64);
        let redirect_policy = if monitor.max_redirects <= 0 {
            reqwest::redirect::Policy::none()
        } else {
            reqwest::redirect::Policy::limited(monitor.max_redirects as usize)
        };

        let client = match reqwest::Client::builder()
            .timeout(timeout)
            .redirect(redirect_policy)
            .danger_accept_invalid_certs(monitor.ignore_tls != 0)
            .user_agent("Beacon-Monitor/0.1")
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                return CheckResult {
                    status: MonitorStatus::Down,
                    msg: format!("HTTP client error: {}", e),
                    ping_ms: None,
                };
            }
        };

        let method = Method::from_str(&monitor.method.to_uppercase()).unwrap_or(Method::GET);
        let mut req = client.request(method, url);

        // Custom headers
        if let Some(headers_str) = monitor.headers.as_deref() {
            if let Ok(map) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(headers_str) {
                let mut header_map = HeaderMap::new();
                for (k, v) in map {
                    if let (Ok(name), Some(val_str)) = (HeaderName::from_str(&k), v.as_str()) {
                        if let Ok(val) = HeaderValue::from_str(val_str) {
                            header_map.insert(name, val);
                        }
                    }
                }
                req = req.headers(header_map);
            }
        }

        // Auth
        if monitor.auth_method.as_deref() == Some("basic") {
            let user = monitor.basic_auth_user.as_deref().unwrap_or("");
            req = req.basic_auth(user, monitor.basic_auth_pass.as_deref());
        }

        // Body
        if let Some(body) = monitor.body.as_deref() {
            if !body.is_empty() {
                req = req.body(body.to_string());
            }
        }

        let start = Instant::now();
        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                return CheckResult {
                    status: MonitorStatus::Down,
                    msg: format!("Request failed: {}", e),
                    ping_ms: None,
                };
            }
        };

        let ping_ms = start.elapsed().as_millis() as i64;
        let status_code = resp.status().as_u16();
        let status_ok = is_status_accepted(status_code, &monitor.accepted_status_codes);

        if !status_ok {
            return CheckResult {
                status: MonitorStatus::Down,
                msg: format!("HTTP {} (not in accepted status codes)", status_code),
                ping_ms: Some(ping_ms),
            };
        }

        // Keyword or JSON query check
        if monitor.monitor_type == "keyword" {
            let body_text = resp.text().await.unwrap_or_default();
            if let Some(kw) = monitor.keyword.as_deref() {
                if !kw.is_empty() {
                    let found = body_text.contains(kw);
                    let ok = if monitor.invert_keyword != 0 { !found } else { found };
                    if !ok {
                        return CheckResult {
                            status: MonitorStatus::Down,
                            msg: if monitor.invert_keyword != 0 {
                                format!("HTTP {}, inverted keyword '{}' found", status_code, kw)
                            } else {
                                format!("HTTP {}, keyword '{}' not found", status_code, kw)
                            },
                            ping_ms: Some(ping_ms),
                        };
                    }
                }
            }
        } else if monitor.monitor_type == "json-query" {
            let body_text = resp.text().await.unwrap_or_default();
            if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&body_text) {
                if let Some(path) = monitor.json_path.as_deref() {
                    let extracted = extract_json_path(&json_val, path);
                    let expected = monitor.expected_value.as_deref().unwrap_or("");
                    let actual_str = extracted.map(value_to_string).unwrap_or_default();
                    if actual_str != expected {
                        return CheckResult {
                            status: MonitorStatus::Down,
                            msg: format!(
                                "JSON query '{}' expected '{}', got '{}'",
                                path, expected, actual_str
                            ),
                            ping_ms: Some(ping_ms),
                        };
                    }
                }
            } else {
                return CheckResult {
                    status: MonitorStatus::Down,
                    msg: format!("HTTP {}, response is not valid JSON", status_code),
                    ping_ms: Some(ping_ms),
                };
            }
        }

        CheckResult {
            status: MonitorStatus::Up,
            msg: format!("{} - OK", status_code),
            ping_ms: Some(ping_ms),
        }
    }
}

fn is_status_accepted(code: u16, accepted_json: &str) -> bool {
    let ranges: Vec<String> = serde_json::from_str(accepted_json).unwrap_or_else(|_| vec!["200-299".to_string()]);
    if ranges.is_empty() {
        return (200..300).contains(&code);
    }
    for r in ranges {
        if let Some((start_s, end_s)) = r.split_once('-') {
            if let (Ok(s), Ok(e)) = (start_s.trim().parse::<u16>(), end_s.trim().parse::<u16>()) {
                if code >= s && code <= e {
                    return true;
                }
            }
        } else if let Ok(exact) = r.trim().parse::<u16>() {
            if code == exact {
                return true;
            }
        }
    }
    false
}

fn extract_json_path<'a>(val: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let clean = path.trim_start_matches('$').trim_start_matches('.');
    if clean.is_empty() {
        return Some(val);
    }
    let mut curr = val;
    for part in clean.split('.') {
        if let Some(obj) = curr.as_object() {
            curr = obj.get(part)?;
        } else if let Ok(idx) = part.parse::<usize>() {
            curr = curr.get(idx)?;
        } else {
            return None;
        }
    }
    Some(curr)
}

fn value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Null => "null".to_string(),
        other => other.to_string(),
    }
}
