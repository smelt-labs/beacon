pub mod api_keys;
pub mod auth;
pub mod badges;
pub mod maintenance;
pub mod metrics;
pub mod monitors;
pub mod notifications;
pub mod proxies;
pub mod push;
pub mod settings;
pub mod status_pages;
pub mod tags;
pub mod ws;

use crate::state::AppState;
use axum::{
    routing::{delete, get, post},
    Router,
};

pub fn router() -> Router<AppState> {
    Router::new()
        // Info & Auth
        .route("/api/info", get(settings::get_info))
        .route("/api/auth/status", get(auth::auth_status))
        .route("/api/auth/setup", post(auth::setup))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/change-password", post(auth::change_password))
        .route("/api/auth/2fa/setup", post(auth::setup_2fa))
        .route("/api/auth/2fa/enable", post(auth::enable_2fa))
        .route("/api/auth/2fa/disable", post(auth::disable_2fa))
        // Monitors
        .route("/api/monitors", get(monitors::list_monitors).post(monitors::create_monitor))
        .route(
            "/api/monitors/{id}",
            get(monitors::get_monitor)
                .put(monitors::update_monitor)
                .delete(monitors::delete_monitor),
        )
        .route("/api/monitors/{id}/pause", post(monitors::pause_monitor))
        .route("/api/monitors/{id}/resume", post(monitors::resume_monitor))
        .route("/api/monitors/{id}/heartbeats", get(monitors::get_heartbeats))
        .route("/api/monitors/{id}/stats", get(monitors::get_monitor_stats))
        // Notifications
        .route(
            "/api/notifications",
            get(notifications::list_notifications).post(notifications::create_notification),
        )
        .route("/api/notifications/{id}", delete(notifications::delete_notification))
        .route("/api/notifications/{id}/test", post(notifications::test_notification))
        // Proxies
        .route("/api/proxies", get(proxies::list_proxies).post(proxies::create_proxy))
        .route("/api/proxies/{id}", delete(proxies::delete_proxy))
        // Tags
        .route("/api/tags", get(tags::list_tags).post(tags::create_tag))
        .route("/api/tags/{id}", delete(tags::delete_tag))
        // Status Pages & Incidents
        .route(
            "/api/status-pages",
            get(status_pages::list_status_pages).post(status_pages::create_status_page),
        )
        .route(
            "/api/status-pages/{slug}",
            get(status_pages::get_public_status_page).put(status_pages::update_status_page),
        )
        .route("/api/status-pages/{slug}/incidents", post(status_pages::post_incident))
        .route(
            "/api/status-pages/{slug}/incidents/{incident_id}/resolve",
            post(status_pages::resolve_incident),
        )
        // Maintenance
        .route(
            "/api/maintenance",
            get(maintenance::list_maintenance).post(maintenance::create_maintenance),
        )
        .route("/api/maintenance/{id}/toggle", post(maintenance::toggle_maintenance))
        .route("/api/maintenance/{id}", delete(maintenance::delete_maintenance))
        // Settings & Maintenance Ops
        .route(
            "/api/settings",
            get(settings::get_settings).put(settings::update_settings),
        )
        .route("/api/database/shrink", post(settings::shrink_database))
        // Push, Badges, Metrics & WebSocket
        .route("/api/push/{token}", get(push::push_heartbeat).post(push::push_heartbeat))
        .route("/api/badge/{id}/status", get(badges::badge_status))
        .route("/api/badge/{id}/uptime", get(badges::badge_uptime))
        .route("/api/badge/{id}/ping", get(badges::badge_ping))
        .route(
            "/api/api-keys",
            get(api_keys::list_api_keys).post(api_keys::create_api_key),
        )
        .route("/api/api-keys/{id}", delete(api_keys::delete_api_key))
        .route("/metrics", get(metrics::prometheus_metrics))
        .route("/ws", get(ws::ws_handler))
}
