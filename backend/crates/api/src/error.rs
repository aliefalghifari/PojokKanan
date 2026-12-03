use academic_core::DomainError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

/// Error HTTP dengan envelope seragam sesuai `docs/api.md`.
#[derive(Debug)]
pub enum ApiError {
    Validation(String),
    InvalidCredentials,
    Unauthenticated,
    Forbidden(String),
    PasswordChangeRequired,
    NotFound,
    Conflict(String),
    RuleViolation(String),
    RateLimited,
    ServiceUnavailable(String),
    Internal(anyhow::Error),
}

impl ApiError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    pub fn rule_violation(message: impl Into<String>) -> Self {
        Self::RuleViolation(message.into())
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::ServiceUnavailable(message.into())
    }
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        match error {
            DomainError::PasswordTooShort { min } => {
                ApiError::validation(format!("Password minimal {min} karakter"))
            }
            DomainError::PasswordTooLong { max } => {
                ApiError::validation(format!("Password maksimal {max} karakter"))
            }
            DomainError::PasswordUnchanged => {
                ApiError::rule_violation("Password baru tidak boleh sama dengan password lama")
            }
            DomainError::InvalidCurrentPassword => ApiError::validation("Password lama salah"),
            DomainError::InvalidCredentials => ApiError::InvalidCredentials,
            DomainError::SessionInvalid => ApiError::Unauthenticated,
            DomainError::PasswordChangeRequired => ApiError::PasswordChangeRequired,
            DomainError::RateLimited => ApiError::RateLimited,
            DomainError::InvalidEmail => ApiError::validation("Format email tidak valid"),
            DomainError::EmailTaken => ApiError::conflict("Email sudah dipakai"),
            DomainError::UserNotFound => ApiError::NotFound,
            DomainError::LastAdmin => {
                ApiError::rule_violation("Admin terakhir tidak boleh diturunkan atau dinonaktifkan")
            }
            DomainError::Storage => {
                ApiError::Internal(anyhow::anyhow!("kesalahan penyimpanan auth"))
            }
            DomainError::PasswordHash => {
                ApiError::Internal(anyhow::anyhow!("gagal memproses password"))
            }
        }
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        if matches!(error, sqlx::Error::RowNotFound) {
            return Self::NotFound;
        }

        tracing::error!(error = %error, "database error");
        Self::Internal(error.into())
    }
}

#[derive(Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<serde_json::Value>,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Validation(message) => (StatusCode::BAD_REQUEST, "VALIDATION_FAILED", message),
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHENTICATED",
                "Email atau password salah".to_string(),
            ),
            Self::Unauthenticated => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHENTICATED",
                "Sesi tidak valid atau sudah berakhir".to_string(),
            ),
            Self::Forbidden(message) => (StatusCode::FORBIDDEN, "FORBIDDEN", message),
            Self::PasswordChangeRequired => (
                StatusCode::FORBIDDEN,
                "PASSWORD_CHANGE_REQUIRED",
                "Ganti password terlebih dahulu".to_string(),
            ),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "Data tidak ditemukan".to_string(),
            ),
            Self::Conflict(message) => (StatusCode::CONFLICT, "CONFLICT", message),
            Self::RuleViolation(message) => {
                (StatusCode::UNPROCESSABLE_ENTITY, "RULE_VIOLATION", message)
            }
            Self::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "Terlalu banyak percobaan, coba lagi nanti".to_string(),
            ),
            Self::ServiceUnavailable(message) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
                message,
            ),
            Self::Internal(error) => {
                tracing::error!(error = %error, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL",
                    "Terjadi kesalahan pada server".to_string(),
                )
            }
        };

        let body = ErrorEnvelope {
            error: ErrorBody {
                code,
                message,
                details: None,
            },
        };

        (status, Json(body)).into_response()
    }
}
