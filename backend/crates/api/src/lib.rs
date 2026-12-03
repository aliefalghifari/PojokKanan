//! Lapisan HTTP Academic Hub.
//!
//! Aturan: hanya routing, ekstraksi input, validasi bentuk, dan pemetaan error.
//! Logika domain ada di `academic_core`; SQL hanya di implementasi repository.

pub mod config;
pub mod cookies;
pub mod error;
pub mod extract;
pub mod middleware;
pub mod routes;
pub mod state;

use axum::{
    http::{header, HeaderValue, Method},
    middleware as axum_middleware,
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

use crate::{middleware::origin_guard, state::AppState};

pub fn build_router(state: AppState) -> anyhow::Result<Router> {
    let allowed_origin = HeaderValue::from_str(&state.config.cors_allowed_origin)
        .map_err(|_| anyhow::anyhow!("CORS_ALLOWED_ORIGIN bukan nilai header yang valid"))?;

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(allowed_origin))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::ACCEPT]);

    Ok(Router::new()
        .route("/api/v1/health", get(routes::health::health))
        .route("/api/v1/health/db", get(routes::health::health_db))
        .route("/api/v1/auth/login", post(routes::auth::login))
        .route("/api/v1/auth/logout", post(routes::auth::logout))
        .route("/api/v1/auth/logout-all", post(routes::auth::logout_all))
        .route("/api/v1/auth/me", get(routes::auth::me))
        .route(
            "/api/v1/auth/change-password",
            post(routes::auth::change_password),
        )
        .route(
            "/api/v1/admin/users",
            get(routes::admin::list_users).post(routes::admin::create_user),
        )
        .route(
            "/api/v1/admin/users/{id}/role",
            axum::routing::patch(routes::admin::change_role),
        )
        .route(
            "/api/v1/admin/users/{id}/reset-password",
            post(routes::admin::reset_password),
        )
        .route(
            "/api/v1/admin/users/{id}/disable",
            post(routes::admin::disable_user),
        )
        .route(
            "/api/v1/admin/users/{id}/enable",
            post(routes::admin::enable_user),
        )
        .route(
            "/api/v1/admin/audit-logs",
            get(routes::admin::list_audit_logs),
        )
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            origin_guard,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state))
}
