use std::{net::SocketAddr, str::FromStr};

use academic_api::{build_router, config::Config, state::AppState};
use anyhow::{Context, Result};
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions},
    PgPool,
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,api=debug,academic_core=debug"));

    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = Config::from_env()?;

    // Koneksi lambat supaya server tetap bisa start dan melaporkan status DB
    // lewat /api/v1/health/db saat database belum siap.
    let connect_options = PgConnectOptions::from_str(&config.database_url)
        .context("DATABASE_URL tidak valid")?
        .statement_cache_capacity(0);

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(5)
        .connect_lazy_with(connect_options);

    let bind_addr: SocketAddr = config
        .bind_addr
        .parse()
        .context("BIND_ADDR tidak valid, contoh: 127.0.0.1:8080")?;

    let app = build_router(AppState::new(pool, config))?;
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;

    tracing::info!(%bind_addr, "api listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "gagal memasang signal handler");
    }
}
