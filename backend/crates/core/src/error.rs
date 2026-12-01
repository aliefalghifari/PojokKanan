use thiserror::Error;

/// Kesalahan domain. Petakan ke status HTTP di lapisan `api`, bukan sebaliknya.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("password minimal {min} karakter")]
    PasswordTooShort { min: usize },

    #[error("password maksimal {max} karakter")]
    PasswordTooLong { max: usize },

    #[error("password baru tidak boleh sama dengan password lama")]
    PasswordUnchanged,

    #[error("gagal memproses password")]
    PasswordHash,
}
