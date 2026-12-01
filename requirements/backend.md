# Dependensi Backend

Versi di bawah adalah yang terpasang di `backend/Cargo.toml`. `Cargo.lock` mengunci resolusi aktual dan wajib di-commit.

## Runtime

| Crate | Versi | Alasan |
|-------|-------|--------|
| `axum` | 0.8.9 | HTTP framework, terintegrasi dengan Tower |
| `tokio` | 1.54.1 | Async runtime (macro, multi-thread, signal) |
| `serde` + `serde_json` | 1.0.229 / 1.0.154 | Serialisasi JSON |
| `sqlx` | 0.9.1 | Query async, pool, dan migrasi |
| `tower-http` | 0.7.1 | Middleware: tracing, CORS, compression |
| `tracing` + `tracing-subscriber` | 0.1.41 / 0.3.23 | Logging terstruktur dengan `EnvFilter` |
| `thiserror` | 2.0.21 | Error domain di `academic-core` |
| `anyhow` | 1.0.105 | Error lapisan aplikasi/binary |
| `uuid` | 1.29.3 | ID entitas (v4, serde) |
| `dotenvy` | 0.15.7 | Memuat `.env` saat dev |

## Auth & keamanan

| Crate | Versi | Alasan |
|-------|-------|--------|
| `argon2` | 0.6.0 | Argon2id untuk hash password (PHC string) |
| `rand` | 0.10.4 | Salt 16 byte, token sesi 32 byte, password sementara |
| `sha2` | 0.11.3 | Hash token sesi sebelum disimpan |
| `hex` | 0.4.3 | Encoding token ke bentuk yang aman di cookie |
| `rpassword` | 7.5.5 | Input password interaktif pada binary `create-admin` |

## Direncanakan (belum dipasang)

| Crate | Alasan |
|-------|--------|
| `axum-extra` (fitur `cookie`) | Cookie ter-tipe saat endpoint auth diimplementasikan |
| `tower-governor` | Rate limit login per IP |
| `subtle` | Perbandingan konstan-waktu untuk hash token |

## Ditolak

| Crate | Alasan tidak dipakai |
|-------|----------------------|
| `bcrypt` | Argon2id lebih kuat terhadap serangan GPU/ASIC |
| `jsonwebtoken` | Sesi opaque lebih mudah dicabut dan tidak membocorkan klaim |
| `supabase-rs` | Supabase hanya dipakai sebagai Postgres; tidak perlu SDK |
| `config` | Konfigurasi cukup dari env dengan validasi manual; menghindari lapisan tambahan |
| ORM (Diesel/SeaORM) | `sqlx` cukup; query eksplisit lebih mudah diaudit |

## Catatan teknis

- Parameter Argon2 adalah konstanta di `crates/core/src/password.rs`, tidak tersebar.
- `argon2` 0.6 memakai `hash_password_with_salt(password, salt_bytes)`; salt berupa byte mentah 16 byte, bukan `SaltString`.
- `sqlx` 0.9 mengekspor `PgPoolOptions` dari `sqlx::postgres`, bukan root crate.
- Kenaikan parameter Argon2 harus disertai jalur rehash saat login (`needs_rehash`).
