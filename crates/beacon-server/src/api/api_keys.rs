use crate::api::auth::AuthUser;
use crate::db::models::ApiKey;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
pub struct CreateApiKeyInput {
    pub name: String,
    pub expires_at: Option<String>,
}

pub fn hash_api_key(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

pub async fn list_api_keys(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let keys: Vec<ApiKey> =
        sqlx::query_as("SELECT * FROM api_keys WHERE user_id = ? ORDER BY id DESC")
            .bind(auth.id)
            .fetch_all(&state.db)
            .await?;
    Ok(Json(json!({ "ok": true, "apiKeys": keys })))
}

pub async fn create_api_key(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateApiKeyInput>,
) -> AppResult<Json<serde_json::Value>> {
    if input.name.trim().is_empty() {
        return Err(AppError::BadRequest("API key name is required".to_string()));
    }

    let raw_secret = uuid::Uuid::new_v4().to_string().replace('-', "");
    let full_key = format!("bk_{}", raw_secret);
    let prefix = full_key[..10].to_string();
    let key_hash = hash_api_key(&full_key);

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO api_keys (user_id, name, key_hash, key_prefix, expires_at)
         VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(auth.id)
    .bind(input.name.trim())
    .bind(&key_hash)
    .bind(&prefix)
    .bind(&input.expires_at)
    .fetch_one(&state.db)
    .await?;

    let api_key: ApiKey = sqlx::query_as("SELECT * FROM api_keys WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(json!({
        "ok": true,
        "apiKey": api_key,
        "key": full_key
    })))
}

pub async fn delete_api_key(
    auth: AuthUser,
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let res = sqlx::query("DELETE FROM api_keys WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("API key not found".to_string()));
    }
    Ok(Json(json!({ "ok": true })))
}
