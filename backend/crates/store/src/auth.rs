use academic_core::{
    auth::{Account, AuthRepository, AuthSession, SessionScope},
    error::DomainError,
    user::{Role, User},
};
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository auth berbasis PostgreSQL.
///
/// Semua error SQL dipetakan ke [`DomainError::Storage`] setelah dicatat ke
/// log. Detail teknis tidak boleh bocor ke respons HTTP.
#[derive(Debug, Clone)]
pub struct PostgresAuthRepository {
    pool: PgPool,
}

impl PostgresAuthRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

fn storage_error(error: sqlx::Error) -> DomainError {
    tracing::error!(%error, "auth repository error");
    DomainError::Storage
}

#[derive(Debug, sqlx::FromRow)]
struct AccountRow {
    id: Uuid,
    email: String,
    password_hash: String,
    role: String,
    status: String,
    timezone: String,
    must_change_password: bool,
    temporary_password_expired: bool,
    locked: bool,
}

impl TryFrom<AccountRow> for Account {
    type Error = DomainError;

    fn try_from(row: AccountRow) -> Result<Self, Self::Error> {
        let Some(role) = Role::parse(&row.role) else {
            tracing::error!(user_id = %row.id, role = %row.role, "role pengguna tidak dikenal");
            return Err(DomainError::Storage);
        };

        Ok(Self {
            user: User {
                id: row.id,
                email: row.email,
                role,
                must_change_password: row.must_change_password,
                timezone: row.timezone,
            },
            password_hash: row.password_hash,
            active: row.status == "active",
            temporary_password_expired: row.temporary_password_expired,
            locked: row.locked,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SessionRow {
    session_id: Uuid,
    token_hash: Vec<u8>,
    session_scope: String,
    user_id: Uuid,
    email: String,
    password_hash: String,
    role: String,
    status: String,
    timezone: String,
    must_change_password: bool,
    temporary_password_expired: bool,
    locked: bool,
}

impl TryFrom<SessionRow> for AuthSession {
    type Error = DomainError;

    fn try_from(row: SessionRow) -> Result<Self, Self::Error> {
        let Some(scope) = SessionScope::parse(&row.session_scope) else {
            tracing::error!(session_id = %row.session_id, "scope sesi tidak dikenal");
            return Err(DomainError::Storage);
        };

        let account = Account::try_from(AccountRow {
            id: row.user_id,
            email: row.email,
            password_hash: row.password_hash,
            role: row.role,
            status: row.status,
            timezone: row.timezone,
            must_change_password: row.must_change_password,
            temporary_password_expired: row.temporary_password_expired,
            locked: row.locked,
        })?;

        Ok(Self {
            session_id: row.session_id,
            account,
            scope,
            token_hash: row.token_hash,
        })
    }
}

#[async_trait]
impl AuthRepository for PostgresAuthRepository {
    async fn find_account_by_email(&self, email: &str) -> Result<Option<Account>, DomainError> {
        let row = sqlx::query_as::<_, AccountRow>(
            r#"
            select id,
                   email::text as email,
                   password_hash,
                   role,
                   status,
                   timezone,
                   must_change_password,
                   coalesce(temp_password_expires_at <= now(), false) as temporary_password_expired,
                   coalesce(locked_until > now(), false) as locked
            from users
            where email = ($1::text)::citext
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(Account::try_from).transpose()
    }

    async fn find_session(&self, token_hash: &[u8]) -> Result<Option<AuthSession>, DomainError> {
        let row = sqlx::query_as::<_, SessionRow>(
            r#"
            select s.id as session_id,
                   s.token_hash,
                   s.scope as session_scope,
                   u.id as user_id,
                   u.email::text as email,
                   u.password_hash,
                   u.role,
                   u.status,
                   u.timezone,
                   u.must_change_password,
                   coalesce(u.temp_password_expires_at <= now(), false) as temporary_password_expired,
                   coalesce(u.locked_until > now(), false) as locked
            from sessions s
            join users u on u.id = s.user_id
            where s.token_hash = $1
              and s.revoked_at is null
              and s.expires_at > now()
            "#,
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(AuthSession::try_from).transpose()
    }

    async fn touch_session(&self, session_id: Uuid) -> Result<(), DomainError> {
        sqlx::query(
            r#"
            update sessions
            set last_seen_at = now()
            where id = $1
            "#,
        )
        .bind(session_id)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(())
    }

    async fn record_failed_login(&self, user_id: Uuid) -> Result<bool, DomainError> {
        let locked = sqlx::query_scalar::<_, bool>(
            r#"
            update users
            set failed_attempts = failed_attempts + 1,
                locked_until = case
                    when failed_attempts + 1 >= 20 then now() + interval '60 minutes'
                    when failed_attempts + 1 >= 15 then now() + interval '15 minutes'
                    when failed_attempts + 1 >= 10 then now() + interval '5 minutes'
                    when failed_attempts + 1 >= 5 then now() + interval '1 minute'
                    else locked_until
                end,
                updated_at = now()
            where id = $1
            returning coalesce(locked_until > now(), false) as locked
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(locked.unwrap_or(false))
    }

    async fn clear_login_failures(&self, user_id: Uuid) -> Result<(), DomainError> {
        sqlx::query(
            r#"
            update users
            set failed_attempts = 0,
                locked_until = null,
                updated_at = now()
            where id = $1
            "#,
        )
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(())
    }

    async fn update_password_hash(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError> {
        sqlx::query(
            r#"
            update users
            set password_hash = $2,
                updated_at = now()
            where id = $1
            "#,
        )
        .bind(user_id)
        .bind(hash)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(())
    }

    async fn create_session(
        &self,
        user_id: Uuid,
        token_hash: &[u8],
        scope: SessionScope,
        user_agent: Option<&str>,
        ip: Option<&str>,
        ttl_minutes: i64,
    ) -> Result<(), DomainError> {
        sqlx::query(
            r#"
            insert into sessions (user_id, token_hash, scope, user_agent, ip, expires_at)
            values ($1, $2, $3, $4, ($5::text)::inet,
                    now() + ($6::bigint * interval '1 minute'))
            "#,
        )
        .bind(user_id)
        .bind(token_hash)
        .bind(scope.as_str())
        .bind(user_agent)
        .bind(ip)
        .bind(ttl_minutes)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(())
    }

    async fn revoke_session(&self, session_id: Uuid) -> Result<(), DomainError> {
        sqlx::query(
            r#"
            update sessions
            set revoked_at = now()
            where id = $1
              and revoked_at is null
            "#,
        )
        .bind(session_id)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(())
    }

    async fn revoke_all_sessions(&self, user_id: Uuid) -> Result<(), DomainError> {
        sqlx::query(
            r#"
            update sessions
            set revoked_at = now()
            where user_id = $1
              and revoked_at is null
            "#,
        )
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(())
    }

    async fn apply_password_change(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError> {
        let mut tx = self.pool.begin().await.map_err(storage_error)?;

        sqlx::query(
            r#"
            update users
            set password_hash = $2,
                must_change_password = false,
                temp_password_expires_at = null,
                password_changed_at = now(),
                failed_attempts = 0,
                locked_until = null,
                updated_at = now()
            where id = $1
            "#,
        )
        .bind(user_id)
        .bind(hash)
        .execute(&mut *tx)
        .await
        .map_err(storage_error)?;

        sqlx::query(
            r#"
            update sessions
            set revoked_at = now()
            where user_id = $1
              and revoked_at is null
            "#,
        )
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(storage_error)?;

        sqlx::query(
            r#"
            insert into audit_logs (actor_id, action, target_type, target_id)
            values ($1, 'user.password_change', 'user', $1)
            "#,
        )
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(storage_error)?;

        tx.commit().await.map_err(storage_error)?;

        Ok(())
    }
}
