use std::{str::FromStr, time::Duration};

use academic_core::{
    auth::{AuthRepository, SessionScope},
    password::{hash_password, verify_password},
    session::hash_token,
};
use academic_store::PostgresAuthRepository;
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

async fn cleanup(pool: &PgPool, email: &str) {
    let _ = sqlx::query(
        r#"
        delete from audit_logs
        where target_type = 'user'
          and target_id = (select id from users where email = ($1::text)::citext)
        "#,
    )
    .bind(email)
    .execute(pool)
    .await;

    let _ = sqlx::query("delete from users where email = ($1::text)::citext")
        .bind(email)
        .execute(pool)
        .await;
}

#[tokio::test]
async fn auth_repository_roundtrip() {
    let Some(url) = test_database_url() else {
        eprintln!("TEST_DATABASE_URL tidak diisi; test repository dilewati");
        return;
    };

    let pool = connect(&url).await;

    let repo = PostgresAuthRepository::new(pool.clone());
    let email = format!("test-auth-{}@example.invalid", Uuid::new_v4());
    let initial_hash = hash_password("password-awal-yang-panjang").expect("hash");

    let user_id: Uuid = sqlx::query_scalar(
        r#"
        insert into users (email, password_hash, must_change_password, temp_password_expires_at)
        values ($1, $2, true, now() + interval '72 hours')
        returning id
        "#,
    )
    .bind(&email)
    .bind(&initial_hash)
    .fetch_one(&pool)
    .await
    .expect("insert user");

    let account = repo
        .find_account_by_email(&email.to_uppercase())
        .await
        .expect("find account")
        .expect("account ada");

    assert_eq!(account.user.id, user_id);
    assert!(account.active);
    assert!(account.user.must_change_password);
    assert!(!account.temporary_password_expired);
    assert!(!account.locked);

    for _ in 0..4 {
        assert!(!repo.record_failed_login(user_id).await.expect("failure"));
    }

    assert!(repo.record_failed_login(user_id).await.expect("failure"));

    let locked = repo
        .find_account_by_email(&email)
        .await
        .expect("find account")
        .expect("account ada");
    assert!(locked.locked);

    repo.clear_login_failures(user_id)
        .await
        .expect("clear failures");

    let cleared = repo
        .find_account_by_email(&email)
        .await
        .expect("find account")
        .expect("account ada");
    assert!(!cleared.locked);

    let full_hash = hash_token("token-penuh");
    repo.create_session(
        user_id,
        &full_hash,
        SessionScope::Full,
        Some("test"),
        Some("127.0.0.1"),
        60,
    )
    .await
    .expect("create session");

    let session = repo
        .find_session(&full_hash)
        .await
        .expect("find session")
        .expect("session ada");
    assert_eq!(session.scope, SessionScope::Full);
    assert_eq!(session.account.user.id, user_id);

    repo.touch_session(session.session_id).await.expect("touch");
    repo.revoke_session(session.session_id)
        .await
        .expect("revoke");

    assert!(repo
        .find_session(&full_hash)
        .await
        .expect("find session")
        .is_none());

    let limited_hash = hash_token("token-terbatas");
    repo.create_session(
        user_id,
        &limited_hash,
        SessionScope::PasswordChange,
        None,
        None,
        15,
    )
    .await
    .expect("create limited session");

    let limited = repo
        .find_session(&limited_hash)
        .await
        .expect("find session")
        .expect("session ada");
    assert_eq!(limited.scope, SessionScope::PasswordChange);

    let new_hash = hash_password("password-baru-yang-panjang").expect("hash");
    repo.apply_password_change(user_id, &new_hash)
        .await
        .expect("apply password change");

    assert!(repo
        .find_session(&limited_hash)
        .await
        .expect("find session")
        .is_none());

    let changed = repo
        .find_account_by_email(&email)
        .await
        .expect("find account")
        .expect("account ada");
    assert!(!changed.user.must_change_password);
    assert!(!changed.temporary_password_expired);
    assert!(verify_password(
        "password-baru-yang-panjang",
        &changed.password_hash
    ));

    let audit_count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from audit_logs
        where actor_id = $1
          and action = 'user.password_change'
        "#,
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .expect("audit count");
    assert_eq!(audit_count, 1);

    cleanup(&pool, &email).await;
}

#[tokio::test]
async fn expired_temporary_password_is_reported() {
    let Some(url) = test_database_url() else {
        eprintln!("TEST_DATABASE_URL tidak diisi; test repository dilewati");
        return;
    };

    let pool = connect(&url).await;

    let repo = PostgresAuthRepository::new(pool.clone());
    let email = format!("test-auth-{}@example.invalid", Uuid::new_v4());
    let hash = hash_password("password-sementara-panjang").expect("hash");

    sqlx::query(
        r#"
        insert into users (email, password_hash, must_change_password, temp_password_expires_at)
        values ($1, $2, true, now() - interval '1 minute')
        "#,
    )
    .bind(&email)
    .bind(&hash)
    .execute(&pool)
    .await
    .expect("insert user");

    let account = repo
        .find_account_by_email(&email)
        .await
        .expect("find account")
        .expect("account ada");

    assert!(account.user.must_change_password);
    assert!(account.temporary_password_expired);

    cleanup(&pool, &email).await;
}
