use std::{str::FromStr, time::Duration};

use academic_core::{
    admin::{AdminRepository, AdminService, AuditFilter},
    auth::{AuthRepository, SessionScope},
    password::{hash_password, verify_password},
    session::hash_token,
    user::Role,
};
use academic_store::{PostgresAdminRepository, PostgresAuthRepository};
use chrono::{Duration as ChronoDuration, Utc};
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions},
    PgPool,
};
use uuid::Uuid;

fn test_database_url() -> Option<String> {
    std::env::var("TEST_DATABASE_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn connect(url: &str) -> PgPool {
    let options = PgConnectOptions::from_str(url)
        .expect("TEST_DATABASE_URL")
        .statement_cache_capacity(0);

    PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(10))
        .connect_with(options)
        .await
        .expect("koneksi database test")
}

async fn cleanup(pool: &PgPool, user_ids: &[Uuid]) {
    let _ = sqlx::query(
        r#"
        delete from audit_logs
        where actor_id = any($1)
           or target_id = any($1)
        "#,
    )
    .bind(user_ids)
    .execute(pool)
    .await;

    let _ = sqlx::query("delete from users where id = any($1)")
        .bind(user_ids)
        .execute(pool)
        .await;
}

#[tokio::test]
async fn admin_repository_manages_accounts_and_writes_audit() {
    let Some(url) = test_database_url() else {
        eprintln!("TEST_DATABASE_URL tidak diisi; test repository dilewati");
        return;
    };

    let pool = connect(&url).await;
    let repo = PostgresAdminRepository::new(pool.clone());
    let service = AdminService::new(std::sync::Arc::new(repo.clone()));

    let actor_email = format!("test-admin-{}@example.invalid", Uuid::new_v4());
    let actor_hash = hash_password("password-admin-yang-panjang").expect("hash");
    let actor_id: Uuid = sqlx::query_scalar(
        r#"
        insert into users (email, password_hash, role)
        values ($1, $2, 'admin')
        returning id
        "#,
    )
    .bind(&actor_email)
    .bind(&actor_hash)
    .fetch_one(&pool)
    .await
    .expect("insert actor");

    let target_email = format!("test-target-{}@example.invalid", Uuid::new_v4());
    let target_hash = hash_password("password-target-yang-panjang").expect("hash");
    let target_id: Uuid = sqlx::query_scalar(
        r#"
        insert into users (email, password_hash)
        values ($1, $2)
        returning id
        "#,
    )
    .bind(&target_email)
    .bind(&target_hash)
    .fetch_one(&pool)
    .await
    .expect("insert target");

    let created_email = format!("test-created-{}@example.invalid", Uuid::new_v4());
    let created_hash = hash_password("password-sementara-baru").expect("hash");
    let expires_at = Utc::now() + ChronoDuration::hours(72);

    let created = repo
        .create_user(
            actor_id,
            &created_email,
            Role::User,
            &created_hash,
            expires_at,
        )
        .await
        .expect("create user");

    assert_eq!(created.email, created_email);
    assert_eq!(created.role, Role::User);
    assert!(created.active);
    assert!(created.must_change_password);
    assert!(created.temporary_password_expires_at.is_some());

    let workspace_count: i64 = sqlx::query_scalar(
        "select count(*) from workspaces where owner_id = $1 and kind = 'personal'",
    )
    .bind(created.id)
    .fetch_one(&pool)
    .await
    .expect("workspace count");
    assert_eq!(workspace_count, 1);

    let membership_count: i64 = sqlx::query_scalar(
        "select count(*) from workspace_memberships where user_id = $1 and role = 'owner'",
    )
    .bind(created.id)
    .fetch_one(&pool)
    .await
    .expect("membership count");
    assert_eq!(membership_count, 1);

    let users = repo.list_users().await.expect("list users");
    assert!(users.iter().any(|user| user.id == created.id));

    // Email duplikat ditolak sebagai konflik.
    let duplicate = repo
        .create_user(
            actor_id,
            &created_email.to_uppercase(),
            Role::User,
            &created_hash,
            expires_at,
        )
        .await;
    assert!(matches!(
        duplicate,
        Err(academic_core::DomainError::EmailTaken)
    ));

    // Sesi pengguna dicabut saat reset password.
    let auth_repo = PostgresAuthRepository::new(pool.clone());
    let token_hash = hash_token("token-uji-admin");
    auth_repo
        .create_session(
            target_id,
            &token_hash,
            SessionScope::Full,
            Some("test"),
            Some("127.0.0.1"),
            60,
        )
        .await
        .expect("create session");

    let new_hash = hash_password("password-target-baru-panjang").expect("hash");
    let reset = repo
        .reset_password(actor_id, target_id, &new_hash, expires_at)
        .await
        .expect("reset password");

    assert!(reset.must_change_password);
    assert!(auth_repo
        .find_session(&token_hash)
        .await
        .expect("find session")
        .is_none());

    let account = auth_repo
        .find_account_by_email(&target_email)
        .await
        .expect("find account")
        .expect("account");
    assert!(verify_password(
        "password-target-baru-panjang",
        &account.password_hash
    ));

    // Promosi lalu demosi peran selalu aman karena aktor tetap admin.
    let promoted = repo
        .set_role(actor_id, target_id, Role::Admin)
        .await
        .expect("promote");
    assert_eq!(promoted.role, Role::Admin);

    let demoted = repo
        .set_role(actor_id, target_id, Role::User)
        .await
        .expect("demote");
    assert_eq!(demoted.role, Role::User);

    let disabled = repo
        .set_active(actor_id, target_id, false)
        .await
        .expect("disable");
    assert!(!disabled.active);

    let enabled = repo
        .set_active(actor_id, target_id, true)
        .await
        .expect("enable");
    assert!(enabled.active);

    // Audit log tercatat dan bisa difilter.
    let filter = AuditFilter {
        actor_id: Some(actor_id),
        ..AuditFilter::default()
    };
    let logs = repo.list_audit_logs(&filter).await.expect("audit logs");
    let actions: Vec<&str> = logs.iter().map(|entry| entry.action.as_str()).collect();

    for expected in [
        "user.create",
        "user.password_reset",
        "user.role_change",
        "user.disable",
        "user.enable",
    ] {
        assert!(actions.contains(&expected), "audit {expected} hilang");
    }

    let create_only = repo
        .list_audit_logs(&AuditFilter {
            actor_id: Some(actor_id),
            action: Some("user.create".to_string()),
            ..AuditFilter::default()
        })
        .await
        .expect("filtered audit");
    assert_eq!(create_only.len(), 1);

    // Service level juga menolak email tidak valid sebelum menyentuh database.
    let actor = created.as_domain_user();
    let invalid = service.create_user(&actor, "bukan-email", Role::User);
    assert!(matches!(
        invalid.await,
        Err(academic_core::DomainError::InvalidEmail)
    ));

    cleanup(&pool, &[actor_id, target_id, created.id]).await;
}
