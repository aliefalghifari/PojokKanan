use axum::{extract::State, Json};
use serde::Serialize;

use crate::{error::ApiError, state::AppState};

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
}

#[derive(Serialize)]
pub struct DbHealthResponse {
    pub status: &'static str,
    pub database: &'static str,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "academic-hub-api",
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub async fn health_db(State(state): State<AppState>) -> Result<Json<DbHealthResponse>, ApiError> {
    sqlx::query_scalar::<_, i32>("select 1")
        .fetch_one(&state.db)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "database health check gagal");
            ApiError::service_unavailable("Database tidak tersedia")
        })?;

    Ok(Json(DbHealthResponse {
        status: "ok",
        database: "ok",
    }))
}
