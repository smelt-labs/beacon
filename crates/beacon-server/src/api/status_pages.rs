use crate::api::auth::AuthUser;
use crate::api::monitors::calc_uptime;
use crate::db::models::{Heartbeat, Incident, Monitor, StatusPage, StatusPageGroup};
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct CreateStatusPageInput {
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateStatusPageInput {
    pub title: String,
    pub description: Option<String>,
    pub published: Option<bool>,
    pub show_tags: Option<bool>,
    pub show_powered_by: Option<bool>,
    pub footer_text: Option<String>,
    pub custom_css: Option<String>,
    pub groups: Option<Vec<StatusPageGroupInput>>,
}

#[derive(Deserialize)]
pub struct StatusPageGroupInput {
    pub name: String,
    pub monitor_ids: Vec<i64>,
}

#[derive(Deserialize)]
pub struct IncidentInput {
    pub title: String,
    pub content: String,
    pub style: Option<String>,
}

pub async fn list_status_pages(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let pages: Vec<StatusPage> = sqlx::query_as("SELECT * FROM status_pages ORDER BY id ASC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true, "statusPages": pages })))
}

pub async fn create_status_page(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateStatusPageInput>,
) -> AppResult<Json<serde_json::Value>> {
    let slug = input.slug.trim().to_lowercase().replace(' ', "-");
    if slug.is_empty() || input.title.trim().is_empty() {
        return Err(AppError::BadRequest("Slug and title are required".to_string()));
    }

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO status_pages (slug, title, description) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(&slug)
    .bind(input.title.trim())
    .bind(input.description.as_deref().unwrap_or(""))
    .fetch_one(&state.db)
    .await?;

    let page: StatusPage = sqlx::query_as("SELECT * FROM status_pages WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(json!({ "ok": true, "statusPage": page })))
}

pub async fn update_status_page(
    _auth: AuthUser,
    Path(slug): Path<String>,
    State(state): State<AppState>,
    Json(input): Json<UpdateStatusPageInput>,
) -> AppResult<Json<serde_json::Value>> {
    let page: StatusPage = sqlx::query_as("SELECT * FROM status_pages WHERE slug = ?")
        .bind(&slug)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Status page not found".to_string()))?;

    sqlx::query(
        "UPDATE status_pages SET title = ?, description = ?, published = ?, show_tags = ?, show_powered_by = ?, footer_text = ?, custom_css = ? WHERE id = ?",
    )
    .bind(input.title.trim())
    .bind(input.description.as_deref().unwrap_or(&page.description))
    .bind(input.published.map(|b| if b { 1 } else { 0 }).unwrap_or(page.published))
    .bind(input.show_tags.map(|b| if b { 1 } else { 0 }).unwrap_or(page.show_tags))
    .bind(input.show_powered_by.map(|b| if b { 1 } else { 0 }).unwrap_or(page.show_powered_by))
    .bind(input.footer_text.as_deref().or(page.footer_text.as_deref()))
    .bind(input.custom_css.as_deref().or(page.custom_css.as_deref()))
    .bind(page.id)
    .execute(&state.db)
    .await?;

    if let Some(groups) = input.groups {
        sqlx::query("DELETE FROM status_page_groups WHERE status_page_id = ?")
            .bind(page.id)
            .execute(&state.db)
            .await?;

        for (idx, g) in groups.into_iter().enumerate() {
            let gid: i64 = sqlx::query_scalar(
                "INSERT INTO status_page_groups (status_page_id, name, weight) VALUES (?, ?, ?) RETURNING id",
            )
            .bind(page.id)
            .bind(g.name.trim())
            .bind((idx + 1) as i64)
            .fetch_one(&state.db)
            .await?;

            for (m_idx, mid) in g.monitor_ids.into_iter().enumerate() {
                let _ = sqlx::query(
                    "INSERT OR IGNORE INTO status_page_monitors (group_id, monitor_id, weight) VALUES (?, ?, ?)",
                )
                .bind(gid)
                .bind(mid)
                .bind((m_idx + 1) as i64)
                .execute(&state.db)
                .await;
            }
        }
    }

    Ok(Json(json!({ "ok": true })))
}

pub async fn get_public_status_page(
    Path(slug): Path<String>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    let page: StatusPage =
        sqlx::query_as("SELECT * FROM status_pages WHERE slug = ? AND published = 1")
            .bind(&slug)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Status page not found".to_string()))?;

    let groups: Vec<StatusPageGroup> = sqlx::query_as(
        "SELECT * FROM status_page_groups WHERE status_page_id = ? ORDER BY weight ASC",
    )
    .bind(page.id)
    .fetch_all(&state.db)
    .await?;

    let mut group_views = Vec::new();
    for g in groups {
        let monitors: Vec<Monitor> = sqlx::query_as(
            "SELECT m.* FROM monitors m
             JOIN status_page_monitors spm ON m.id = spm.monitor_id
             WHERE spm.group_id = ?
             ORDER BY spm.weight ASC",
        )
        .bind(g.id)
        .fetch_all(&state.db)
        .await?;

        let mut monitor_items = Vec::new();
        for m in monitors {
            let mut beats: Vec<Heartbeat> = sqlx::query_as(
                "SELECT * FROM heartbeats WHERE monitor_id = ? ORDER BY id DESC LIMIT 30",
            )
            .bind(m.id)
            .fetch_all(&state.db)
            .await?;
            beats.reverse();
            let uptime_24h = calc_uptime(&state.db, m.id, "-24 hours").await;
            monitor_items.push(json!({
                "id": m.id,
                "name": m.name,
                "type": m.monitor_type,
                "uptime_24h": uptime_24h,
                "heartbeats": beats,
            }));
        }

        group_views.push(json!({
            "id": g.id,
            "name": g.name,
            "monitors": monitor_items,
        }));
    }

    let incidents: Vec<Incident> = sqlx::query_as(
        "SELECT * FROM incidents WHERE status_page_id = ? AND active = 1 ORDER BY id DESC",
    )
    .bind(page.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({
        "ok": true,
        "config": page,
        "groups": group_views,
        "incidents": incidents,
    })))
}

pub async fn post_incident(
    _auth: AuthUser,
    Path(slug): Path<String>,
    State(state): State<AppState>,
    Json(input): Json<IncidentInput>,
) -> AppResult<Json<serde_json::Value>> {
    let page: StatusPage = sqlx::query_as("SELECT * FROM status_pages WHERE slug = ?")
        .bind(&slug)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Status page not found".to_string()))?;

    // Unpin previous active incidents
    sqlx::query("UPDATE incidents SET pin = 0 WHERE status_page_id = ?")
        .bind(page.id)
        .execute(&state.db)
        .await?;

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO incidents (status_page_id, title, content, style, pin, active)
         VALUES (?, ?, ?, ?, 1, 1) RETURNING id",
    )
    .bind(page.id)
    .bind(input.title.trim())
    .bind(input.content.trim())
    .bind(input.style.as_deref().unwrap_or("warning"))
    .fetch_one(&state.db)
    .await?;

    let incident: Incident = sqlx::query_as("SELECT * FROM incidents WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(json!({ "ok": true, "incident": incident })))
}

pub async fn resolve_incident(
    _auth: AuthUser,
    Path((_slug, incident_id)): Path<(String, i64)>,
    State(state): State<AppState>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("UPDATE incidents SET pin = 0, active = 0, updated_at = datetime('now') WHERE id = ?")
        .bind(incident_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}
