use std::sync::Arc;

use academic_core::{admin::AdminService, auth::AuthService};
use academic_store::{PostgresAdminRepository, PostgresAuthRepository};
use sqlx::PgPool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub auth: Arc<AuthService>,
    pub admin: Arc<AdminService>,
}

impl AppState {
    pub fn new(db: PgPool, config: Config) -> Self {
        let full_session_minutes = config.session_ttl_hours.saturating_mul(60);
        let auth_repository = Arc::new(PostgresAuthRepository::new(db.clone()));
        let admin_repository = Arc::new(PostgresAdminRepository::new(db.clone()));
        let auth = Arc::new(AuthService::new(auth_repository, full_session_minutes));
        let admin = Arc::new(AdminService::new(admin_repository));

        Self::with_services(db, config, auth, admin)
    }

    /// Dipakai test untuk menyuntikkan repository pengganti tanpa database.
    pub fn with_auth(db: PgPool, config: Config, auth: Arc<AuthService>) -> Self {
        let admin = Arc::new(AdminService::new(Arc::new(PostgresAdminRepository::new(
            db.clone(),
        ))));

        Self::with_services(db, config, auth, admin)
    }

    pub fn with_services(
        db: PgPool,
        config: Config,
        auth: Arc<AuthService>,
        admin: Arc<AdminService>,
    ) -> Self {
        Self {
            db,
            config: Arc::new(config),
            auth,
            admin,
        }
    }
}
