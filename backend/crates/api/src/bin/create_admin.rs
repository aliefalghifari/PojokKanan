//! Membuat admin pertama.
//!
//! Password diminta secara interaktif, bukan lewat argumen, supaya tidak
//! tersimpan di shell history. Jalankan sekali setelah migrasi.

use std::{env, str::FromStr};

use academic_core::password::hash_password;
use anyhow::{bail, Context, Result};
use sqlx::{postgres::PgConnectOptions, PgPool};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let mut email = None;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--email" => email = args.next(),
            "-h" | "--help" => {
                println!("Usage: create-admin --email <email>");
                return Ok(());
            }
            other => bail!("argumen tidak dikenal: {other}"),
        }
    }

    let email = email.context("--email wajib diisi")?.trim().to_lowercase();

    if !email.contains('@') || email.len() < 3 {
        bail!("email tidak valid");
    }

    let password = rpassword::prompt_password("Password admin: ")?;
    let confirmation = rpassword::prompt_password("Ulangi password admin: ")?;

    if password != confirmation {
        bail!("password tidak sama");
    }

    let password_hash = hash_password(&password)?;

    let database_url = env::var("DATABASE_URL")
        .context("DATABASE_URL wajib diisi (lihat backend/.env.example)")?;

    let options = PgConnectOptions::from_str(&database_url)?.statement_cache_capacity(0);

    let pool = PgPool::connect_with(options).await?;
    let mut tx = pool.begin().await?;

    let user_id: Uuid = sqlx::query_scalar(
        r#"
        insert into users (email, password_hash, role)
        values ($1, $2, 'admin')
        returning id
        "#,
    )
    .bind(&email)
    .bind(&password_hash)
    .fetch_one(&mut *tx)
    .await
    .with_context(|| format!("gagal membuat admin {email}; email mungkin sudah dipakai"))?;

    sqlx::query(
        r#"
        insert into workspaces (owner_id, kind, name)
        values ($1, 'personal', 'Personal')
        "#,
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into workspace_memberships (workspace_id, user_id, role)
        select id, $1, 'owner' from workspaces where owner_id = $1
        "#,
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into audit_logs (actor_id, action, target_type, target_id)
        values ($1, 'user.create', 'user', $1)
        "#,
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    println!("Admin dibuat: {email} (id: {user_id})");

    Ok(())
}
