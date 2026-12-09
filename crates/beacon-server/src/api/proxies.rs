use crate::api::auth::AuthUser;
use crate::db::models::Proxy;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct ProxyInput {
    pub protocol: String,
    pub host: String,
    pub port: i64,
    pub auth: Option<bool>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub active: Option<bool>,
    pub is_default: Option<bool>,
}

pub async fn list_proxies(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let proxies: Vec<Proxy> =
        sqlx::query_as("SELECT * FROM proxies WHERE user_id = ? ORDER BY id DESC")
            .bind(auth.id)
            .fetch_all(&state.db)
            .await?;
    Ok(Json(json!({ "ok": true, "proxies": proxies })))
}

pub async fn create_proxy(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<ProxyInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.host.trim().is_empty() || input.port <= 0 {
        return Err(AppError::BadRequest("Host and valid port are required".to_string()));
    }

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO proxies (user_id, protocol, host, port, auth, username, password, active, is_default)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(auth.id)
    .bind(input.protocol.trim())
    .bind(input.host.trim())
    .bind(input.port)
    .bind(if input.auth.unwrap_or(false) { 1 } else { 0 })
    .bind(&input.username)
    .bind(&input.password)
    .bind(if input.active.unwrap_or(true) { 1 } else { 0 })
    .bind(if input.is_default.unwrap_or(false) { 1 } else { 0 })
    .fetch_one(&state.db)
    .await?;

    let proxy: Proxy = sqlx::query_as("SELECT * FROM proxies WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(json!({ "ok": true, "proxy": proxy })))
}

pub async fn delete_proxy(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("DELETE FROM proxies WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Proxy not found".to_string()));
    }
    Ok(Json(json!({ "ok": true })))
}
