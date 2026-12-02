//! Layanan autentikasi: login, verifikasi sesi, logout, dan ganti password.
//!
//! Lapisan ini tidak tahu HTTP. Cookie, header, dan status code diurus oleh
//! crate `api`. Repository abstrak memisahkan aturan bisnis dari SQL.

use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    error::DomainError,
    login_limiter::LoginRateLimiter,
    password,
    session::{self, SessionToken},
    user::User,
};

/// Sesi terbatas untuk pengguna yang wajib mengganti password.
pub const PASSWORD_CHANGE_SESSION_MINUTES: i64 = 15;
/// Masa berlaku password sementara yang diterbitkan admin.
pub const TEMPORARY_PASSWORD_TTL_HOURS: i64 = 72;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionScope {
    Full,
    PasswordChange,
}

impl SessionScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::PasswordChange => "password_change",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "full" => Some(Self::Full),
            "password_change" => Some(Self::PasswordChange),
            _ => None,
        }
    }
}

/// Data akun internal. `password_hash` tidak pernah keluar dari service.
#[derive(Debug, Clone)]
pub struct Account {
    pub user: User,
    pub password_hash: String,
    pub active: bool,
    /// `true` bila password sementara sudah lewat 72 jam.
    pub temporary_password_expired: bool,
    /// `true` bila `locked_until` di database masih di masa depan.
    pub locked: bool,
}

#[derive(Debug, Clone)]
pub struct AuthSession {
    pub session_id: Uuid,
    pub account: Account,
    pub scope: SessionScope,
    /// Hash token yang tersimpan. Dipakai untuk perbandingan konstan-waktu.
    pub token_hash: Vec<u8>,
}

impl AuthSession {
    pub fn user(&self) -> &User {
        &self.account.user
    }

    pub fn must_change_password(&self) -> bool {
        self.account.user.must_change_password
    }
}

#[derive(Debug, Clone)]
pub struct ClientInfo<'a> {
    pub ip: Option<&'a str>,
    pub user_agent: Option<&'a str>,
}

impl ClientInfo<'_> {
    fn ip_or_unknown(&self) -> &str {
        self.ip.unwrap_or("unknown")
    }
}

#[derive(Debug, Clone)]
pub struct LoginResult {
    pub user: User,
    /// Token mentah. Hanya boleh dikirim lewat cookie `HttpOnly`.
    pub token: String,
    pub expires_in_seconds: i64,
}

/// Operasi penyimpanan yang dibutuhkan layanan auth.
///
/// Implementasi konkret ada di crate `store`. Trait ini sengaja tidak memakai
/// tipe HTTP agar `core` tetap independen dari Axum.
#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn find_account_by_email(&self, email: &str) -> Result<Option<Account>, DomainError>;

    /// Hanya mengembalikan sesi yang belum dicabut dan belum kedaluwarsa.
    async fn find_session(&self, token_hash: &[u8]) -> Result<Option<AuthSession>, DomainError>;

    async fn touch_session(&self, session_id: Uuid) -> Result<(), DomainError>;

    /// Menaikkan `failed_attempts` dan mengembalikan `true` bila akun sekarang
    /// terkunci.
    async fn record_failed_login(&self, user_id: Uuid) -> Result<bool, DomainError>;

    async fn clear_login_failures(&self, user_id: Uuid) -> Result<(), DomainError>;

    async fn update_password_hash(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError>;

    async fn create_session(
        &self,
        user_id: Uuid,
        token_hash: &[u8],
        scope: SessionScope,
        user_agent: Option<&str>,
        ip: Option<&str>,
        ttl_minutes: i64,
    ) -> Result<(), DomainError>;

    async fn revoke_session(&self, session_id: Uuid) -> Result<(), DomainError>;

    async fn revoke_all_sessions(&self, user_id: Uuid) -> Result<(), DomainError>;

    /// Menyimpan hash baru, membersihkan flag password sementara, mencabut
    /// semua sesi, dan menulis audit log dalam satu transaksi.
    async fn apply_password_change(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError>;
}

pub struct AuthService {
    repo: Arc<dyn AuthRepository>,
    limiter: LoginRateLimiter,
    dummy_hash: String,
    full_session_minutes: i64,
}

impl AuthService {
    pub fn new(repo: Arc<dyn AuthRepository>, full_session_minutes: i64) -> Self {
        // Hash dummy dipakai saat email tidak dikenal agar biaya verifikasi
        // Argon2id tetap sama. Gagal membuat hash di sini berarti konfigurasi
        // Argon2 rusak dan tidak ada gunanya melanjutkan proses.
        let dummy_hash = password::hash_password("dummy-password-yang-panjang")
            .expect("konfigurasi Argon2 harus valid");

        Self {
            repo,
            limiter: LoginRateLimiter::new(),
            dummy_hash,
            full_session_minutes: full_session_minutes.max(1),
        }
    }

    pub async fn login(
        &self,
        email: &str,
        password: &str,
        client: ClientInfo<'_>,
    ) -> Result<LoginResult, DomainError> {
        let email = normalize_email(email);
        let ip = client.ip_or_unknown();

        // Batasi input sebelum verifikasi Argon2 agar body besar tidak menjadi
        // vektor pemborosan CPU.
        if email.is_empty()
            || email.len() > 254
            || password.is_empty()
            || password.chars().count() > password::MAX_PASSWORD_LEN
        {
            return Err(DomainError::InvalidCredentials);
        }

        if self.limiter.is_limited(&email, ip) {
            return Err(DomainError::RateLimited);
        }

        let Some(account) = self.repo.find_account_by_email(&email).await? else {
            // Verifikasi dummy supaya waktu respons tidak membedakan email
            // yang terdaftar dan yang tidak.
            let _ = password::verify_password(password, &self.dummy_hash);

            if self.limiter.record_failure(&email, ip) {
                return Err(DomainError::RateLimited);
            }

            return Err(DomainError::InvalidCredentials);
        };

        if !account.active {
            let _ = password::verify_password(password, &account.password_hash);

            if self.limiter.record_failure(&email, ip) {
                return Err(DomainError::RateLimited);
            }

            return Err(DomainError::InvalidCredentials);
        }

        if account.locked {
            // Tetap lakukan verifikasi agar waktu respons setara. Respons
            // dibuat generik (bukan 429) supaya lockout persisten tidak
            // membedakan email terdaftar dari yang tidak.
            let _ = password::verify_password(password, &account.password_hash);
            return Err(DomainError::InvalidCredentials);
        }

        if !password::verify_password(password, &account.password_hash) {
            let now_locked = self.repo.record_failed_login(account.user.id).await?;
            self.limiter.record_failure(&email, ip);

            return Err(if now_locked {
                DomainError::RateLimited
            } else {
                DomainError::InvalidCredentials
            });
        }

        if account.user.must_change_password && account.temporary_password_expired {
            // Password sementara yang kedaluwarsa harus diterbitkan ulang oleh
            // admin. Jangan bocorkan alasan spesifik ke klien.
            return Err(DomainError::InvalidCredentials);
        }

        self.limiter.record_success(&email, ip);
        self.repo.clear_login_failures(account.user.id).await?;

        // Rehash transparan bila parameter tersimpan lebih lemah.
        if password::needs_rehash(&account.password_hash) {
            let hash = password::hash_password(password)?;
            self.repo
                .update_password_hash(account.user.id, &hash)
                .await?;
        }

        let scope = if account.user.must_change_password {
            SessionScope::PasswordChange
        } else {
            SessionScope::Full
        };

        let ttl_minutes = match scope {
            SessionScope::PasswordChange => PASSWORD_CHANGE_SESSION_MINUTES,
            SessionScope::Full => self.full_session_minutes,
        };

        let token = SessionToken::generate();
        self.repo
            .create_session(
                account.user.id,
                &token.hash(),
                scope,
                client.user_agent,
                client.ip,
                ttl_minutes,
            )
            .await?;

        Ok(LoginResult {
            user: account.user,
            token: token.expose().to_string(),
            expires_in_seconds: ttl_minutes * 60,
        })
    }

    pub async fn authenticate(&self, token: &str) -> Result<AuthSession, DomainError> {
        let token_hash = session::hash_token(token);
        let Some(auth_session) = self.repo.find_session(&token_hash).await? else {
            return Err(DomainError::SessionInvalid);
        };

        // Dipertahankan sebagai pemeriksaan eksplisit: repository boleh berubah
        // tanpa melemahkan jaminan perbandingan konstan-waktu di aplikasi.
        if !session::constant_time_eq(&auth_session.token_hash, &token_hash) {
            return Err(DomainError::SessionInvalid);
        }

        if !auth_session.account.active {
            return Err(DomainError::SessionInvalid);
        }

        self.repo.touch_session(auth_session.session_id).await?;

        Ok(auth_session)
    }

    pub async fn logout(&self, auth_session: &AuthSession) -> Result<(), DomainError> {
        self.repo.revoke_session(auth_session.session_id).await
    }

    pub async fn logout_all(&self, auth_session: &AuthSession) -> Result<(), DomainError> {
        self.repo
            .revoke_all_sessions(auth_session.account.user.id)
            .await
    }

    pub async fn change_password(
        &self,
        auth_session: &AuthSession,
        current_password: &str,
        new_password: &str,
        client: ClientInfo<'_>,
    ) -> Result<LoginResult, DomainError> {
        if !password::verify_password(current_password, &auth_session.account.password_hash) {
            return Err(DomainError::InvalidCurrentPassword);
        }

        if current_password == new_password {
            return Err(DomainError::PasswordUnchanged);
        }

        password::validate_password(new_password)?;
        let hash = password::hash_password(new_password)?;

        self.repo
            .apply_password_change(auth_session.account.user.id, &hash)
            .await?;

        self.limiter
            .record_success(&auth_session.account.user.email, client.ip_or_unknown());

        let token = SessionToken::generate();
        self.repo
            .create_session(
                auth_session.account.user.id,
                &token.hash(),
                SessionScope::Full,
                client.user_agent,
                client.ip,
                self.full_session_minutes,
            )
            .await?;

        let mut user = auth_session.account.user.clone();
        user.must_change_password = false;

        Ok(LoginResult {
            user,
            token: token.expose().to_string(),
            expires_in_seconds: self.full_session_minutes * 60,
        })
    }
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_scope_roundtrip() {
        assert_eq!(SessionScope::parse("full"), Some(SessionScope::Full));
        assert_eq!(
            SessionScope::parse("password_change"),
            Some(SessionScope::PasswordChange)
        );
        assert_eq!(SessionScope::parse("lain"), None);
    }

    #[test]
    fn email_is_normalized() {
        assert_eq!(normalize_email("  User@Example.COM "), "user@example.com");
    }
}
