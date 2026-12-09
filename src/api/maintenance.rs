use crate::api::auth::AuthUser;
use crate::db::models::Maintenance;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct MaintenanceInput {
    pub title: String,
    pub description: Option<String>,
    pub strategy: Option<String>,
    pub active: Option<bool>,
    pub monitor_ids: Option<Vec<i64>>,
}

pub async fn list_maintenance(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let items: Vec<Maintenance> =
        sqlx::query_as("SELECT * FROM maintenance WHERE user_id = ? ORDER BY id DESC")
            .bind(auth.id)
            .fetch_all(&state.db)
            .await?;
    Ok(Json(json!({ "ok": true, "maintenance": items })))
}

pub async fn create_maintenance(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<MaintenanceInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.title.trim().is_empty() {
        return Err(AppError::BadRequest("Title is required".to_string()));
    }
    let strategy = input.strategy.unwrap_or_else(|| "manual".to_string());
    let active = if input.active.unwrap_or(true) { 1 } else { 0 };

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO maintenance (user_id, title, description, strategy, active) VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(auth.id)
    .bind(input.title.trim())
    .bind(input.description.as_deref().unwrap_or(""))
    .bind(&strategy)
    .bind(active)
    .fetch_one(&state.db)
    .await?;

    if let Some(mids) = input.monitor_ids {
        for mid in mids {
            let _ = sqlx::query(
                "INSERT OR IGNORE INTO maintenance_monitor (maintenance_id, monitor_id) VALUES (?, ?)",
            )
            .bind(id)
            .bind(mid)
            .execute(&state.db)
            .await;
        }
    }

    let item: Maintenance = sqlx::query_as("SELECT * FROM maintenance WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true, "maintenance": item })))
}

pub async fn toggle_maintenance(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("UPDATE maintenance SET active = CASE WHEN active = 1 THEN 0 ELSE 1 END WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_maintenance(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("DELETE FROM maintenance WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}
