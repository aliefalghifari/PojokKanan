use academic_core::{
    admin::{AdminRepository, AdminUser, AuditEntry, AuditFilter},
    error::DomainError,
    user::Role,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository admin berbasis PostgreSQL.
///
/// Semua operasi yang mengubah akun berjalan dalam satu transaksi: perubahan
/// data, pencabutan sesi, dan penulisan audit log tidak boleh terpisah.
#[derive(Debug, Clone)]
pub struct PostgresAdminRepository {
    pool: PgPool,
}

impl PostgresAdminRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn storage_error(error: sqlx::Error) -> DomainError {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.code().as_deref() == Some("23505") {
            return DomainError::EmailTaken;
        }
    }

    tracing::error!(%error, "admin repository error");
    DomainError::Storage
}

#[derive(Debug, sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    role: String,
    status: String,
    must_change_password: bool,
    timezone: String,
    created_at: DateTime<Utc>,
    temporary_password_expires_at: Option<DateTime<Utc>>,
}

impl TryFrom<UserRow> for AdminUser {
    type Error = DomainError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let Some(role) = Role::parse(&row.role) else {
            tracing::error!(user_id = %row.id, role = %row.role, "role pengguna tidak dikenal");
            return Err(DomainError::Storage);
        };

        Ok(Self {
            id: row.id,
            email: row.email,
            role,
            active: row.status == "active",
            must_change_password: row.must_change_password,
            timezone: row.timezone,
            created_at: row.created_at,
            temporary_password_expires_at: row.temporary_password_expires_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct AuditRow {
    id: i64,
    actor_id: Option<Uuid>,
    actor_email: Option<String>,
    action: String,
    target_type: Option<String>,
    target_id: Option<Uuid>,
    metadata: serde_json::Value,
    created_at: DateTime<Utc>,
}

impl From<AuditRow> for AuditEntry {
    fn from(row: AuditRow) -> Self {
        Self {
            id: row.id,
            actor_id: row.actor_id,
            actor_email: row.actor_email,
            action: row.action,
            target_type: row.target_type,
            target_id: row.target_id,
            metadata: row.metadata,
            created_at: row.created_at,
        }
    }
}

/// Menulis audit log di dalam transaksi yang sedang berjalan.
async fn write_audit(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor_id: Uuid,
    action: &str,
    target_id: Uuid,
    metadata: serde_json::Value,
) -> Result<(), DomainError> {
    sqlx::query(
        r#"
        insert into audit_logs (actor_id, action, target_type, target_id, metadata)
        values ($1, $2, 'user', $3, $4)
        "#,
    )
    .bind(actor_id)
    .bind(action)
    .bind(target_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await
    .map_err(storage_error)?;

    Ok(())
}

async fn revoke_sessions(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
) -> Result<(), DomainError> {
    sqlx::query(
        r#"
        update sessions
        set revoked_at = now()
        where user_id = $1
          and revoked_at is null
        "#,
    )
    .bind(user_id)
    .execute(&mut **tx)
    .await
    .map_err(storage_error)?;

    Ok(())
}

#[async_trait]
impl AdminRepository for PostgresAdminRepository {
    async fn list_users(&self) -> Result<Vec<AdminUser>, DomainError> {
        let rows = sqlx::query_as::<_, UserRow>(
            r#"
            select id,
                   email::text as email,
                   role,
                   status,
                   must_change_password,
                   timezone,
                   created_at,
                   temp_password_expires_at as temporary_password_expires_at
            from users
            order by created_at, id
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(storage_error)?;

        rows.into_iter().map(AdminUser::try_from).collect()
    }

    async fn find_user(&self, user_id: Uuid) -> Result<Option<AdminUser>, DomainError> {
        let row = sqlx::query_as::<_, UserRow>(
            r#"
            select id,
                   email::text as email,
                   role,
                   status,
                   must_change_password,
                   timezone,
                   created_at,
                   temp_password_expires_at as temporary_password_expires_at
            from users
            where id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(AdminUser::try_from).transpose()
    }

    async fn create_user(
        &self,
        actor_id: Uuid,
        email: &str,
        role: Role,
        password_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<AdminUser, DomainError> {
        let mut tx = self.pool.begin().await.map_err(storage_error)?;

        let row = sqlx::query_as::<_, UserRow>(
            r#"
            insert into users (email, password_hash, role, must_change_password, temp_password_expires_at)
            values (($1::text)::citext, $2, $3, true, $4)
            returning id,
                      email::text as email,
                      role,
                      status,
                      must_change_password,
                      timezone,
                      created_at,
                      temp_password_expires_at as temporary_password_expires_at
            "#,
        )
        .bind(email)
        .bind(password_hash)
        .bind(role.as_str())
        .bind(expires_at)
        .fetch_one(&mut *tx)
        .await
        .map_err(storage_error)?;

        sqlx::query(
            r#"
            insert into workspaces (owner_id, kind, name)
            values ($1, 'personal', 'Personal')
            "#,
        )
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(storage_error)?;

        sqlx::query(
            r#"
            insert into workspace_memberships (workspace_id, user_id, role)
            select id, $1, 'owner' from workspaces where owner_id = $1
            "#,
        )
        .bind(row.id)
        .execute(&mut *tx)
        .await
        .map_err(storage_error)?;

        write_audit(
            &mut tx,
            actor_id,
            "user.create",
            row.id,
            json!({ "role": role.as_str() }),
        )
        .await?;

        tx.commit().await.map_err(storage_error)?;

        AdminUser::try_from(row)
    }

    async fn set_role(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        role: Role,
    ) -> Result<AdminUser, DomainError> {
        let mut tx = self.pool.begin().await.map_err(storage_error)?;

        // Kunci baris target supaya dua admin tidak bisa saling menurunkan
        // secara bersamaan sampai menyisakan nol admin aktif.
        let current = sqlx::query_as::<_, UserRow>(
            r#"
            select id,
                   email::text as email,
                   role,
                   status,
                   must_change_password,
                   timezone,
                   created_at,
                   temp_password_expires_at as temporary_password_expires_at
            from users
            where id = $1
            for update
            "#,
        )
        .bind(target_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(storage_error)?
        .ok_or(DomainError::UserNotFound)?;

        if current.role == "admin" && current.status == "active" && role != Role::Admin {
            let other_admins: i64 = sqlx::query_scalar(
                r#"
                select count(*)
                from users
                where role = 'admin'
                  and status = 'active'
                  and id <> $1
                "#,
            )
            .bind(target_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(storage_error)?;

            if other_admins == 0 {
                return Err(DomainError::LastAdmin);
            }
        }

        let row = sqlx::query_as::<_, UserRow>(
            r#"
            update users
            set role = $2,
                updated_at = now()
            where id = $1
            returning id,
                      email::text as email,
                      role,
                      status,
                      must_change_password,
                      timezone,
                      created_at,
                      temp_password_expires_at as temporary_password_expires_at
            "#,
        )
        .bind(target_id)
        .bind(role.as_str())
        .fetch_one(&mut *tx)
        .await
        .map_err(storage_error)?;

        // Perubahan peran mencabut seluruh sesi aktif pengguna (AGENTS.md #7).
        revoke_sessions(&mut tx, target_id).await?;

        write_audit(
            &mut tx,
            actor_id,
            "user.role_change",
            target_id,
            json!({
                "previous_role": current.role,
                "role": role.as_str(),
            }),
        )
        .await?;

        tx.commit().await.map_err(storage_error)?;

        AdminUser::try_from(row)
    }

    async fn reset_password(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        password_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<AdminUser, DomainError> {
        let mut tx = self.pool.begin().await.map_err(storage_error)?;

        let row = sqlx::query_as::<_, UserRow>(
            r#"
            update users
            set password_hash = $2,
                must_change_password = true,
                temp_password_expires_at = $3,
                failed_attempts = 0,
                locked_until = null,
                updated_at = now()
            where id = $1
            returning id,
                      email::text as email,
                      role,
                      status,
                      must_change_password,
                      timezone,
                      created_at,
                      temp_password_expires_at as temporary_password_expires_at
            "#,
        )
        .bind(target_id)
        .bind(password_hash)
        .bind(expires_at)
        .fetch_optional(&mut *tx)
        .await
        .map_err(storage_error)?
        .ok_or(DomainError::UserNotFound)?;

        revoke_sessions(&mut tx, target_id).await?;

        write_audit(
            &mut tx,
            actor_id,
            "user.password_reset",
            target_id,
            json!({ "expires_at": expires_at }),
        )
        .await?;

        tx.commit().await.map_err(storage_error)?;

        AdminUser::try_from(row)
    }

    async fn set_active(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        active: bool,
    ) -> Result<AdminUser, DomainError> {
        let mut tx = self.pool.begin().await.map_err(storage_error)?;

        let current = sqlx::query_as::<_, UserRow>(
            r#"
            select id,
                   email::text as email,
                   role,
                   status,
                   must_change_password,
                   timezone,
                   created_at,
                   temp_password_expires_at as temporary_password_expires_at
            from users
            where id = $1
            for update
            "#,
        )
        .bind(target_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(storage_error)?
        .ok_or(DomainError::UserNotFound)?;

        if !active && current.status == "active" && current.role == "admin" {
            let other_admins: i64 = sqlx::query_scalar(
                r#"
                select count(*)
                from users
                where role = 'admin'
                  and status = 'active'
                  and id <> $1
                "#,
            )
            .bind(target_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(storage_error)?;

            if other_admins == 0 {
                return Err(DomainError::LastAdmin);
            }
        }

        let row = sqlx::query_as::<_, UserRow>(
            r#"
            update users
            set status = $2,
                failed_attempts = case when $2 = 'active' then 0 else failed_attempts end,
                locked_until = case when $2 = 'active' then null else locked_until end,
                updated_at = now()
            where id = $1
            returning id,
                      email::text as email,
                      role,
                      status,
                      must_change_password,
                      timezone,
                      created_at,
                      temp_password_expires_at as temporary_password_expires_at
            "#,
        )
        .bind(target_id)
        .bind(if active { "active" } else { "disabled" })
        .fetch_one(&mut *tx)
        .await
        .map_err(storage_error)?;

        if !active {
            revoke_sessions(&mut tx, target_id).await?;
        }

        write_audit(
            &mut tx,
            actor_id,
            if active {
                "user.enable"
            } else {
                "user.disable"
            },
            target_id,
            json!({ "status": if active { "active" } else { "disabled" } }),
        )
        .await?;

        tx.commit().await.map_err(storage_error)?;

        AdminUser::try_from(row)
    }

    async fn list_audit_logs(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, DomainError> {
        let rows = sqlx::query_as::<_, AuditRow>(
            r#"
            select a.id,
                   a.actor_id,
                   u.email::text as actor_email,
                   a.action,
                   a.target_type,
                   a.target_id,
                   a.metadata,
                   a.created_at
            from audit_logs a
            left join users u on u.id = a.actor_id
            where ($1::uuid is null or a.actor_id = $1)
              and ($2::text is null or a.action = $2)
              and ($3::timestamptz is null or a.created_at >= $3)
              and ($4::timestamptz is null or a.created_at < $4)
            order by a.created_at desc, a.id desc
            limit $5
            "#,
        )
        .bind(filter.actor_id)
        .bind(filter.action.as_deref())
        .bind(filter.from)
        .bind(filter.to)
        .bind(filter.normalized_limit())
        .fetch_all(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(rows.into_iter().map(AuditEntry::from).collect())
    }
}
