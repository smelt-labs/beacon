use crate::api::monitors::calc_uptime;
use crate::db::models::{Heartbeat, Monitor};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    http::{header::CONTENT_TYPE, StatusCode},
    response::IntoResponse,
};

pub async fn badge_status(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let monitor: Option<Monitor> = sqlx::query_as("SELECT * FROM monitors WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();

    let Some(m) = monitor else {
        return render_svg("status", "not found", "#64748b");
    };

    if m.active == 0 {
        return render_svg("status", "paused", "#64748b");
    }

    let last: Option<Heartbeat> = sqlx::query_as(
        "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();

    let (text, color) = match last.map(|h| h.status) {
        Some(1) => ("up", "#10b981"),
        Some(0) => ("down", "#ef4444"),
        Some(3) => ("maintenance", "#0ea5e9"),
        _ => ("pending", "#f59e0b"),
    };

    render_svg("status", text, color)
}

pub async fn badge_uptime(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let uptime = calc_uptime(&state.db, id, "-24 hours").await;
    let color = if uptime >= 99.0 {
        "#10b981"
    } else if uptime >= 95.0 {
        "#f59e0b"
    } else {
        "#ef4444"
    };
    render_svg("uptime (24h)", &format!("{:.2}%", uptime), color)
}

pub async fn badge_ping(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let avg_ping: Option<f64> = sqlx::query_scalar(
        "SELECT AVG(ping) FROM heartbeats WHERE monitor_id = ? AND ping IS NOT NULL AND time >= datetime('now', '-24 hours')",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .unwrap_or(None);

    let text = avg_ping
        .map(|p| format!("{} ms", p.round() as i64))
        .unwrap_or_else(|| "N/A".to_string());

    render_svg("avg ping", &text, "#3b82f6")
}

fn render_svg(label: &str, value: &str, color: &str) -> (StatusCode, [(axum::http::header::HeaderName, &'static str); 2], String) {
    let label_w = (label.len() * 7 + 16).max(50);
    let value_w = (value.len() * 7 + 16).max(46);
    let total_w = label_w + value_w;
    let label_x = label_w / 2;
    let value_x = label_w + value_w / 2;

    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total_w}" height="20" role="img" aria-label="{label}: {value}">
  <linearGradient id="s" x2="0" y2="100%">
    <stop offset="0" stop-color="#bbb" stop-opacity=".1"/>
    <stop offset="1" stop-opacity=".1"/>
  </linearGradient>
  <clipPath id="r">
    <rect width="{total_w}" height="20" rx="3" fill="#fff"/>
  </clipPath>
  <g clip-path="url(#r)">
    <rect width="{label_w}" height="20" fill="#334155"/>
    <rect x="{label_w}" width="{value_w}" height="20" fill="{color}"/>
    <rect width="{total_w}" height="20" fill="url(#s)"/>
  </g>
  <g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" text-rendering="geometricPrecision" font-size="11">
    <text x="{label_x}" y="14">{label}</text>
    <text x="{value_x}" y="14" font-weight="bold">{value}</text>
  </g>
</svg>"##
    );

    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, "image/svg+xml"),
            (axum::http::header::CACHE_CONTROL, "no-cache, no-store, must-revalidate"),
        ],
        svg,
    )
}
