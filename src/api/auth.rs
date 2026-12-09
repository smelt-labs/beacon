use crate::db::models::User;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{FromRequestParts, State},
    http::{header::AUTHORIZATION, request::Parts},
    Json,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub username: String,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i64,
    pub username: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let raw_api_key = parts
            .headers
            .get("x-api-key")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string())
            .or_else(|| {
                parts
                    .headers
                    .get(AUTHORIZATION)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.strip_prefix("Bearer "))
                    .filter(|t| t.starts_with("bk_"))
                    .map(|s| s.to_string())
            });

        if let Some(api_key) = raw_api_key {
            let key_hash = crate::api::api_keys::hash_api_key(&api_key);
            let row: Option<(i64, String)> = sqlx::query_as(
                "SELECT u.id, u.username FROM api_keys ak
                 JOIN users u ON ak.user_id = u.id
                 WHERE ak.key_hash = ? AND ak.active = 1 AND u.active = 1
                   AND (ak.expires_at IS NULL OR ak.expires_at > datetime('now'))",
            )
            .bind(&key_hash)
            .fetch_optional(&state.db)
            .await?;

            let (id, username) =
                row.ok_or_else(|| AppError::Unauthorized("Invalid or expired API key".to_string()))?;
            return Ok(AuthUser { id, username });
        }

        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".to_string()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Authorization format".to_string()))?;

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))?;

        Ok(AuthUser {
            id: token_data.claims.sub,
            username: token_data.claims.username,
        })
    }
}

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

pub async fn auth_status(State(state): State<AppState>) -> AppResult<Json<serde_json::Value>> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({
        "ok": true,
        "needSetup": count == 0
    })))
}

pub async fn setup(
    State(state): State<AppState>,
    Json(req): Json<AuthRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    if count > 0 {
        return Err(AppError::Conflict("Admin user already exists".to_string()));
    }

    if req.username.trim().is_empty() || req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Username required and password must be at least 6 characters".to_string(),
        ));
    }

    let hash = hash_password(&req.password)?;
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash) VALUES (?, ?) RETURNING id",
    )
    .bind(req.username.trim())
    .bind(&hash)
    .fetch_one(&state.db)
    .await?;

    // Create a default status page
    let _ = sqlx::query(
        "INSERT OR IGNORE INTO status_pages (slug, title, description) VALUES ('default', 'Beacon Status', 'System operational status')",
    )
    .execute(&state.db)
    .await;

    let token = create_jwt(user_id, req.username.trim(), &state.config.jwt_secret)?;
    Ok(Json(json!({
        "ok": true,
        "token": token,
        "user": { "id": user_id, "username": req.username.trim() }
    })))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<AuthRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let user: Option<User> = sqlx::query_as("SELECT * FROM users WHERE username = ? AND active = 1")
        .bind(req.username.trim())
        .fetch_optional(&state.db)
        .await?;

    let user = user.ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;
    if !verify_password(&req.password, &user.password_hash) {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let token = create_jwt(user.id, &user.username, &state.config.jwt_secret)?;
    Ok(Json(json!({
        "ok": true,
        "token": token,
        "user": { "id": user.id, "username": user.username, "timezone": user.timezone }
    })))
}

pub async fn me(auth: AuthUser) -> AppResult<Json<serde_json::Value>> {
    Ok(Json(json!({
        "ok": true,
        "user": { "id": auth.id, "username": auth.username }
    })))
}

pub async fn change_password(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if req.new_password.len() < 6 {
        return Err(AppError::BadRequest(
            "New password must be at least 6 characters".to_string(),
        ));
    }

    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(auth.id)
        .fetch_one(&state.db)
        .await?;

    if !verify_password(&req.current_password, &user.password_hash) {
        return Err(AppError::Unauthorized("Current password is incorrect".to_string()));
    }

    let new_hash = hash_password(&req.new_password)?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(&new_hash)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "ok": true })))
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Password hashing failed: {}", e)))
}

fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

fn create_jwt(user_id: i64, username: &str, secret: &str) -> AppResult<String> {
    let exp = (chrono::Utc::now() + chrono::Duration::days(30)).timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        username: username.to_string(),
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("JWT encode failed: {}", e)))
}
