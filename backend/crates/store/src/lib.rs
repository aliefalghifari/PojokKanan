//! Implementasi repository PostgreSQL.
//!
//! Satu-satunya crate yang boleh memuat SQL. Tipe domain dan trait repository
//! berasal dari `academic-core`.

pub mod auth;

pub use auth::PostgresAuthRepository;
