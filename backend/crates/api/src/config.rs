use std::env;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub session_cookie_name: String,
    pub session_cookie_domain: Option<String>,
    pub session_ttl_hours: i64,
    pub cors_allowed_origin: String,
    pub cookie_secure: bool,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let database_url = env::var("DATABASE_URL")
            .context("DATABASE_URL wajib diisi (lihat backend/.env.example)")?;

        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

        // `__Secure-` mewajibkan atribut Secure; di dev pakai nama tanpa prefix.
        let session_cookie_name =
            env::var("SESSION_COOKIE_NAME").unwrap_or_else(|_| "session".to_string());

        if !is_valid_cookie_name(&session_cookie_name) {
            anyhow::bail!("SESSION_COOKIE_NAME hanya boleh berisi huruf, angka, '-', '_', dan '.'");
        }

        let session_cookie_domain = env::var("SESSION_COOKIE_DOMAIN")
            .ok()
            .filter(|value| !value.trim().is_empty());

        if let Some(domain) = &session_cookie_domain {
            if !is_valid_cookie_domain(domain) {
                anyhow::bail!("SESSION_COOKIE_DOMAIN bukan nama domain yang valid");
            }
        }

        let session_ttl_hours = env::var("SESSION_TTL_HOURS")
            .ok()
            .and_then(|value| value.parse::<i64>().ok())
            .filter(|hours| *hours > 0)
            .unwrap_or(168);

        let cors_allowed_origin = env::var("CORS_ALLOWED_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:3000".to_string())
            .trim_end_matches('/')
            .to_string();

        Ok(Self {
            cookie_secure: session_cookie_name.starts_with("__Secure-"),
            database_url,
            bind_addr,
            session_cookie_name,
            session_cookie_domain,
            session_ttl_hours,
            cors_allowed_origin,
        })
    }
}

fn is_valid_cookie_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn is_valid_cookie_domain(domain: &str) -> bool {
    let domain = domain.strip_prefix('.').unwrap_or(domain);

    !domain.is_empty()
        && domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'))
        && !domain.contains("..")
}
