//! Domain Academic Hub.
//!
//! Lapisan ini tidak boleh bergantung pada Axum, HTTP, atau detail transport.
//! Semua aturan bisnis dan primitif keamanan (hash password, token sesi) tinggal di sini.

pub mod admin;

pub mod auth;

pub mod error;
pub mod login_limiter;
pub mod password;
pub mod session;
pub mod user;

pub use error::DomainError;
pub use user::Role;
