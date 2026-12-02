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

    #[error("password lama salah")]
    InvalidCurrentPassword,

    /// Sengaja generik: email tidak dikenal, password salah, akun nonaktif, dan
    /// password sementara kedaluwarsa tidak boleh dibedakan oleh klien.
    #[error("email atau password salah")]
    InvalidCredentials,

    #[error("sesi tidak valid atau sudah berakhir")]
    SessionInvalid,

    #[error("ganti password terlebih dahulu")]
    PasswordChangeRequired,

    #[error("terlalu banyak percobaan")]
    RateLimited,

    /// Kegagalan penyimpanan. Detail teknis dicatat oleh implementasi
    /// repository, bukan dibawa ke lapisan domain/HTTP.
    #[error("kesalahan penyimpanan")]
    Storage,

    #[error("gagal memproses password")]
    PasswordHash,
}
