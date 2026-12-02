# Backend — Rust

API dan logika bisnis PojokKanan.

## Rencana stack

| Komponen | Pilihan |
|----------|---------|
| Bahasa | Rust (edition 2021+) |
| Web framework | Axum |
| Async runtime | Tokio |
| Serialisasi | Serde |
| Database | PostgreSQL + SQLx |
| Migrasi | SQLx CLI |
| Observability | tracing + tracing-subscriber |

## Rencana struktur

```
backend/
├── Cargo.toml        # Workspace root
├── crates/
│   ├── api/          # HTTP layer: router, handler, middleware, cookie
│   ├── core/         # Domain: entity, service, repository trait
│   └── store/        # Implementasi repository PostgreSQL (SQL)
├── migrations/       # Migrasi SQL
└── tests/            # Integration test
```

Pemisahan `api`, `core`, dan `store` menjaga logika domain bebas dari detail
HTTP dan SQL.

## Batasan

- Handler HTTP tipis: parsing → panggil service → serialisasi respons.
- Akses database hanya lewat repository: trait di `core`, SQL di `store`.
- Error domain dipetakan ke status HTTP di lapisan `api`, bukan sebaliknya.
- Versi crate dicatat di `../requirements/backend.md`.

## Perintah (setelah scaffold)

```bash
cargo run -p api
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```
