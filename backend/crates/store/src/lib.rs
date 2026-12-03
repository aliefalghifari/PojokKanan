//! Implementasi repository PostgreSQL.
//!
//! Satu-satunya crate yang boleh memuat SQL. Tipe domain dan trait repository
//! berasal dari `academic-core`.

pub mod admin;
pub mod auth;

pub use admin::PostgresAdminRepository;
pub use auth::PostgresAuthRepository;
