use crate::api::auth::AuthUser;
use crate::error::AppResult;
use crate::state::AppState;
use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct UpdateSettingsInput {
    pub settings: std::collections::HashMap<String, String>,
}

pub async fn get_info() -> AppResult<Json<serde_json::Value>> {
    Ok(Json(json!({
        "ok": true,
        "name": "Beacon",
        "version": env!("CARGO_PKG_VERSION"),
        "runtime": "rust-axum",
        "primaryBaseURL": null,
    })))
}

pub async fn get_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM settings")
        .fetch_all(&state.db)
        .await?;
    let map: std::collections::HashMap<String, String> = rows.into_iter().collect();
    Ok(Json(json!({ "ok": true, "settings": map })))
}

pub async fn update_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<UpdateSettingsInput>,
) -> AppResult<Json<serde_json::Value>> {
    for (k, v) in input.settings {
        sqlx::query(
            "INSERT INTO settings (key, value) VALUES (?, ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )
        .bind(&k)
        .bind(&v)
        .execute(&state.db)
        .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn shrink_database(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("VACUUM").execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}
