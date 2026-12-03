//! Layanan administrasi akun.
//!
//! Tanggung jawab:
//! - daftar akun tanpa data sensitif,
//! - buat akun dengan password sementara sekali tampil,
//! - ubah peran, reset password, nonaktifkan/aktifkan,
//! - baca audit log.
//!
//! Otorisasi `role = admin` ditegakkan di lapisan HTTP dari sesi yang dimuat
//! ulang dari database. Lapisan ini hanya menjaga aturan domain yang tidak
//! bergantung pada transport, misalnya "admin terakhir tidak boleh dicabut".

use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::{
    auth::normalize_email,
    error::DomainError,
    password,
    user::{Role, User},
};

/// Batas maksimum email mengikuti praktik umum dan kolom `text`.
const MAX_EMAIL_LEN: usize = 254;
/// Batas jumlah baris audit yang boleh diminta sekali.
pub const DEFAULT_AUDIT_LIMIT: i64 = 100;
pub const MAX_AUDIT_LIMIT: i64 = 500;

/// Data akun yang aman ditampilkan ke admin. Tidak pernah memuat hash atau
/// token sesi.
#[derive(Debug, Clone)]
pub struct AdminUser {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    pub active: bool,
    pub must_change_password: bool,
    pub timezone: String,
    pub created_at: DateTime<Utc>,
    pub temporary_password_expires_at: Option<DateTime<Utc>>,
}

impl AdminUser {
    pub fn as_domain_user(&self) -> User {
        User {
            id: self.id,
            email: self.email.clone(),
            role: self.role,
            must_change_password: self.must_change_password,
            timezone: self.timezone.clone(),
        }
    }
}

/// Hasil pembuatan akun atau reset password. `temporary_password` hanya
/// dikembalikan sekali dan tidak pernah disimpan dalam bentuk plaintext.
#[derive(Debug, Clone)]
pub struct TemporaryPassword {
    pub user: AdminUser,
    pub password: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub id: i64,
    pub actor_id: Option<Uuid>,
    pub actor_email: Option<String>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<Uuid>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct AuditFilter {
    pub actor_id: Option<Uuid>,
    pub action: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
}

impl AuditFilter {
    pub fn normalized_limit(&self) -> i64 {
        self.limit
            .unwrap_or(DEFAULT_AUDIT_LIMIT)
            .clamp(1, MAX_AUDIT_LIMIT)
    }
}

/// Operasi penyimpanan yang dibutuhkan layanan admin.
///
/// Implementasi konkret bertanggung jawab atas transaksi, penulisan
/// `audit_logs`, pencabutan sesi, dan pemeriksaan admin terakhir secara atomik.
#[async_trait]
pub trait AdminRepository: Send + Sync {
    async fn list_users(&self) -> Result<Vec<AdminUser>, DomainError>;

    async fn find_user(&self, user_id: Uuid) -> Result<Option<AdminUser>, DomainError>;

    /// Membuat akun, workspace personal, membership owner, dan audit log dalam
    /// satu transaksi. Mengembalikan [`DomainError::EmailTaken`] bila email
    /// sudah dipakai.
    async fn create_user(
        &self,
        actor_id: Uuid,
        email: &str,
        role: Role,
        password_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<AdminUser, DomainError>;

    /// Mengubah peran dan mencabut seluruh sesi pengguna tersebut. Menolak
    /// [`DomainError::LastAdmin`] bila aksi menyisakan nol admin aktif.
    async fn set_role(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        role: Role,
    ) -> Result<AdminUser, DomainError>;

    /// Menerbitkan password sementara baru dan mencabut seluruh sesi pengguna.
    async fn reset_password(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        password_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<AdminUser, DomainError>;

    /// Mengaktifkan atau menonaktifkan akun. Menonaktifkan admin aktif terakhir
    /// ditolak dengan [`DomainError::LastAdmin`].
    async fn set_active(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        active: bool,
    ) -> Result<AdminUser, DomainError>;

    async fn list_audit_logs(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, DomainError>;
}

pub struct AdminService {
    repo: Arc<dyn AdminRepository>,
}

impl AdminService {
    pub fn new(repo: Arc<dyn AdminRepository>) -> Self {
        Self { repo }
    }

    pub async fn list_users(&self) -> Result<Vec<AdminUser>, DomainError> {
        self.repo.list_users().await
    }

    pub async fn get_user(&self, user_id: Uuid) -> Result<AdminUser, DomainError> {
        self.repo
            .find_user(user_id)
            .await?
            .ok_or(DomainError::UserNotFound)
    }

    pub async fn create_user(
        &self,
        actor: &User,
        email: &str,
        role: Role,
    ) -> Result<TemporaryPassword, DomainError> {
        let email = validate_email(email)?;
        let password = password::generate_temporary_password();
        let hash = password::hash_password(&password)?;
        let expires_at = temporary_password_expiry(Utc::now());

        let user = self
            .repo
            .create_user(actor.id, &email, role, &hash, expires_at)
            .await?;

        Ok(TemporaryPassword {
            user,
            password,
            expires_at,
        })
    }

    pub async fn change_role(
        &self,
        actor: &User,
        target_id: Uuid,
        role: Role,
    ) -> Result<AdminUser, DomainError> {
        self.repo.set_role(actor.id, target_id, role).await
    }

    pub async fn reset_password(
        &self,
        actor: &User,
        target_id: Uuid,
    ) -> Result<TemporaryPassword, DomainError> {
        let password = password::generate_temporary_password();
        let hash = password::hash_password(&password)?;
        let expires_at = temporary_password_expiry(Utc::now());

        let user = self
            .repo
            .reset_password(actor.id, target_id, &hash, expires_at)
            .await?;

        Ok(TemporaryPassword {
            user,
            password,
            expires_at,
        })
    }

    pub async fn disable_user(
        &self,
        actor: &User,
        target_id: Uuid,
    ) -> Result<AdminUser, DomainError> {
        self.repo.set_active(actor.id, target_id, false).await
    }

    pub async fn enable_user(
        &self,
        actor: &User,
        target_id: Uuid,
    ) -> Result<AdminUser, DomainError> {
        self.repo.set_active(actor.id, target_id, true).await
    }

    pub async fn audit_logs(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, DomainError> {
        self.repo.list_audit_logs(filter).await
    }
}

/// Tanggal kedaluwarsa password sementara, dihitung dari waktu server.
pub fn temporary_password_expiry(now: DateTime<Utc>) -> DateTime<Utc> {
    now + Duration::hours(crate::auth::TEMPORARY_PASSWORD_TTL_HOURS)
}

pub fn validate_email(input: &str) -> Result<String, DomainError> {
    let email = normalize_email(input);

    let valid = !email.is_empty()
        && email.len() <= MAX_EMAIL_LEN
        && !email.chars().any(char::is_whitespace)
        && matches!(email.split_once('@'), Some((local, domain))
            if !local.is_empty() && !domain.is_empty() && !domain.contains('@'));

    if !valid {
        return Err(DomainError::InvalidEmail);
    }

    Ok(email)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalized_and_validated() {
        assert_eq!(
            validate_email("  Admin@Example.COM ").expect("valid"),
            "admin@example.com"
        );

        for invalid in ["", "tanpa-at", "@example.com", "admin@", "a b@example.com"] {
            assert_eq!(validate_email(invalid), Err(DomainError::InvalidEmail));
        }
    }

    #[test]
    fn temporary_password_expiry_is_72_hours() {
        let now = Utc::now();
        let expiry = temporary_password_expiry(now);

        assert_eq!(expiry - now, Duration::hours(72));
    }

    #[test]
    fn audit_limit_is_clamped() {
        let filter = AuditFilter {
            limit: Some(10_000),
            ..AuditFilter::default()
        };
        assert_eq!(filter.normalized_limit(), MAX_AUDIT_LIMIT);

        let filter = AuditFilter {
            limit: Some(0),
            ..AuditFilter::default()
        };
        assert_eq!(filter.normalized_limit(), 1);
    }
}
