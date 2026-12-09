use crate::api::auth::AuthUser;
use crate::db::models::Tag;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct TagInput {
    pub name: String,
    pub color: Option<String>,
}

pub async fn list_tags(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let tags: Vec<Tag> = sqlx::query_as("SELECT * FROM tags ORDER BY name ASC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true, "tags": tags })))
}

pub async fn create_tag(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<TagInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() {
        return Err(AppError::BadRequest("Tag name is required".to_string()));
    }
    let color = input.color.unwrap_or_else(|| "#10B981".to_string());
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO tags (name, color) VALUES (?, ?) RETURNING id",
    )
    .bind(input.name.trim())
    .bind(&color)
    .fetch_one(&state.db)
    .await?;

    let tag: Tag = sqlx::query_as("SELECT * FROM tags WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true, "tag": tag })))
}

pub async fn delete_tag(
    _auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("DELETE FROM tags WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}
