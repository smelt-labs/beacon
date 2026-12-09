use crate::api::auth::AuthUser;
use crate::db::models::{MonitorStatus, Notification};
use crate::error::{AppError, AppResult};
use crate::notifications::{send_notification, NotificationPayload};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct NotificationInput {
    pub name: String,
    #[serde(rename = "type")]
    pub notification_type: String,
    pub config: serde_json::Value,
    pub is_default: Option<bool>,
    pub active: Option<bool>,
}

pub async fn list_notifications(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let list: Vec<Notification> =
        sqlx::query_as("SELECT * FROM notifications WHERE user_id = ? ORDER BY id DESC")
            .bind(auth.id)
            .fetch_all(&state.db)
            .await?;
    Ok(Json(json!({ "ok": true, "notifications": list })))
}

pub async fn create_notification(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<NotificationInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() {
        return Err(AppError::BadRequest("Notification name is required".to_string()));
    }
    let config_str = serde_json::to_string(&input.config).unwrap_or_else(|_| "{}".to_string());
    let is_default = if input.is_default.unwrap_or(false) { 1 } else { 0 };
    let active = if input.active.unwrap_or(true) { 1 } else { 0 };

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO notifications (user_id, name, type, config, is_default, active)
         VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(auth.id)
    .bind(input.name.trim())
    .bind(&input.notification_type)
    .bind(&config_str)
    .bind(is_default)
    .bind(active)
    .fetch_one(&state.db)
    .await?;

    let notif: Notification = sqlx::query_as("SELECT * FROM notifications WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(json!({ "ok": true, "notification": notif })))
}

pub async fn delete_notification(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("DELETE FROM notifications WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Notification not found".to_string()));
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn test_notification(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let notif: Notification =
        sqlx::query_as("SELECT * FROM notifications WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(auth.id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Notification not found".to_string()))?;

    let payload = NotificationPayload {
        monitor_id: 0,
        monitor_name: "Beacon Test Monitor".to_string(),
        status: MonitorStatus::Up,
        msg: "This is a test notification from Beacon!".to_string(),
        time: chrono::Utc::now().to_rfc3339(),
        ping_ms: Some(24),
        url: Some("https://example.com".to_string()),
    };

    send_notification(&notif, &payload)
        .await
        .map_err(|e| AppError::BadRequest(format!("Notification test failed: {}", e)))?;

    Ok(Json(json!({ "ok": true, "msg": "Test notification sent" })))
}
