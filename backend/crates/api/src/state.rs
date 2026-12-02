use std::sync::Arc;

use academic_core::auth::AuthService;
use academic_store::PostgresAuthRepository;
use sqlx::PgPool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub auth: Arc<AuthService>,
}

impl AppState {
    pub fn new(db: PgPool, config: Config) -> Self {
        let full_session_minutes = config.session_ttl_hours.saturating_mul(60);
        let repository = Arc::new(PostgresAuthRepository::new(db.clone()));
        let auth = Arc::new(AuthService::new(repository, full_session_minutes));

        Self::with_auth(db, config, auth)
    }

    /// Dipakai test untuk menyuntikkan repository pengganti tanpa database.
    pub fn with_auth(db: PgPool, config: Config, auth: Arc<AuthService>) -> Self {
        Self {
            db,
            config: Arc::new(config),
            auth,
        }
    }
}
