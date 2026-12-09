use crate::api::monitors::calc_uptime;
use crate::db::models::{Heartbeat, Monitor};
use crate::state::AppState;
use axum::{
    extract::State,
    http::{header::CONTENT_TYPE, StatusCode},
    response::IntoResponse,
};
use std::fmt::Write;

pub async fn prometheus_metrics(State(state): State<AppState>) -> impl IntoResponse {
    let monitors: Vec<Monitor> = sqlx::query_as("SELECT * FROM monitors")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let mut out = String::new();
    let _ = writeln!(out, "# HELP monitor_status Monitor Status (1 = UP, 0 = DOWN, 2 = PENDING, 3 = MAINTENANCE)");
    let _ = writeln!(out, "# TYPE monitor_status gauge");
    let _ = writeln!(out, "# HELP monitor_response_time Monitor Response Time (ms)");
    let _ = writeln!(out, "# TYPE monitor_response_time gauge");
    let _ = writeln!(out, "# HELP monitor_uptime_ratio Monitor 24h Uptime Ratio");
    let _ = writeln!(out, "# TYPE monitor_uptime_ratio gauge");

    for m in monitors {
        let name = escape_label(&m.name);
        let mtype = escape_label(&m.monitor_type);
        let url = escape_label(m.url.as_deref().or(m.hostname.as_deref()).unwrap_or(""));
        let labels = format!(
            "monitor_id=\"{}\",monitor_name=\"{}\",monitor_type=\"{}\",monitor_url=\"{}\"",
            m.id, name, mtype, url
        );

        let last: Option<Heartbeat> = sqlx::query_as(
            "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 1",
        )
        .bind(m.id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();

        if let Some(hb) = last {
            let _ = writeln!(out, "monitor_status{{{}}} {}", labels, hb.status);
            if let Some(ping) = hb.ping {
                let _ = writeln!(out, "monitor_response_time{{{}}} {}", labels, ping);
            }
        }

        let uptime = calc_uptime(&state.db, m.id, "-24 hours").await / 100.0;
        let _ = writeln!(out, "monitor_uptime_ratio{{{}}} {:.4}", labels, uptime);
    }

    (
        StatusCode::OK,
        [(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")],
        out,
    )
}

fn escape_label(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}
