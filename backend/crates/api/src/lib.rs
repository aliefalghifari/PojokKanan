//! Lapisan HTTP Academic Hub.
//!
//! Aturan: hanya routing, ekstraksi input, validasi bentuk, dan pemetaan error.
//! Logika domain ada di `academic_core`; SQL hanya di implementasi repository.

pub mod config;
pub mod error;
pub mod middleware;
pub mod routes;
pub mod state;

use axum::{
    http::{header, HeaderValue, Method},
    middleware as axum_middleware,
    routing::get,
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
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            origin_guard,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state))
}
