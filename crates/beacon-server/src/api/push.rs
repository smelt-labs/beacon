use crate::db::models::{Heartbeat, Monitor, MonitorStatus};
use crate::engine::{notify_monitor, record_heartbeat};
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct PushQuery {
    pub status: Option<String>,
    pub msg: Option<String>,
    pub ping: Option<i64>,
}

pub async fn push_heartbeat(
    Path(token): Path<String>,
    Query(q): Query<PushQuery>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let monitor: Monitor = sqlx::query_as(
        "SELECT * FROM monitors WHERE push_token = ? AND type = 'push' AND active = 1",
    )
    .bind(&token)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Push monitor not found or inactive".to_string()))?;

    let status = match q.status.as_deref() {
        Some("down") | Some("0") => MonitorStatus::Down,
        _ => MonitorStatus::Up,
    };
    let msg = q.msg.unwrap_or_else(|| "OK".to_string());

    let last_hb: Option<Heartbeat> = sqlx::query_as(
        "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(monitor.id)
    .fetch_optional(&state.db)
    .await?;

    let important = last_hb
        .map(|h| MonitorStatus::from(h.status) != status)
        .unwrap_or(true);

    record_heartbeat(
        &state.db,
        &state.tx,
        &monitor,
        status,
        &msg,
        q.ping,
        important,
        0,
    )
    .await
    .map_err(AppError::Internal)?;

    if important {
        notify_monitor(&state.db, &monitor, status, &msg, q.ping).await;
    }

    Ok(Json(json!({ "ok": true })))
}
