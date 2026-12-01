# Panduan Development

## Prasyarat

| Tool | Versi minimum | Untuk |
|------|---------------|-------|
| Node.js | 20 LTS | Frontend |
| npm | 10 | Frontend |
| Rust | 1.78 | Backend |
| PostgreSQL | 16 | Database (lokal) atau Supabase Cloud |
| `sqlx-cli` | — | Migrasi (`cargo install sqlx-cli --no-default-features --features postgres,rustls`) |
| Docker | 24 | Opsional, Postgres lokal |

## Environment

```bash
cp backend/.env.example backend/.env
cp frontend/.env.example frontend/.env.local
```

Isi `DATABASE_URL`. Di dev, cookie memakai nama `session` tanpa `Secure`:

```
SESSION_COOKIE_NAME=session
SESSION_COOKIE_DOMAIN=
BIND_ADDR=127.0.0.1:8080
```

Jangan commit `.env` atau `.env.local`.

## Database

```bash
cd backend
sqlx database create
sqlx migrate run
```

Gunakan **satu** database dev terpisah dari Supabase produksi. Jangan menjalankan `sqlx database reset` terhadap database yang berisi data nyata.

Catatan Supabase:
- Pooler transaksi (port 6543) memerlukan `statement_cache_capacity=0`.
- Session mode (port 5432) memerlukan pool kecil (≤ 5).
- Proyek tier gratis bisa auto-pause; aktifkan ulang dari dashboard Supabase.

## Bootstrap admin pertama

Admin pertama dibuat lewat binary khusus, bukan lewat endpoint publik:

```bash
cd backend
cargo run -p api --bin create-admin -- --email admin@example.com
```

Binary meminta password secara interaktif (tidak lewat argumen agar tidak tersimpan di shell history), melakukan hash Argon2id, membuat workspace personal, dan menandai email terverifikasi. Jalankan sekali, lalu kelola admin berikutnya dari panel admin.

## Menjalankan

```bash
# Terminal 1 — backend (http://127.0.0.1:8080)
cd backend
cargo run -p api

# Terminal 2 — frontend (http://localhost:3000)
cd frontend
npm run dev
```

`cargo run -p api` memakai `default-run = "api"`, jadi tidak perlu `--bin`.

Di dev, frontend memanggil `http://localhost:8080` langsung. Keduanya `localhost`, sehingga cookie tetap same-site.

## Pemeriksaan sebelum commit

```bash
cd backend && cargo fmt --check && cargo clippy -- -D warnings && cargo test
cd frontend && npm run lint && npm run typecheck && npm run build
```

## Test yang wajib ada untuk fitur auth

- Login sukses/gagal, termasuk pesan generik untuk email tidak dikenal.
- Rate limit dan lockout setelah percobaan berulang.
- Sesi kedaluwarsa dan sesi yang dicabut ditolak.
- `must_change_password` memblokir endpoint selain ganti password.
- Ganti password mencabut sesi lain.
- User A tidak dapat membaca atau mengubah data user B.
- Endpoint `/admin/*` menolak `role = user`.
- Admin terakhir tidak dapat diturunkan atau dinonaktifkan.

## Konvensi commit

- Satu commit = satu perubahan logis.
- Perubahan skema selalu disertai file migrasi baru; jangan mengedit migrasi yang sudah dijalankan.
- Perubahan kontrak API memperbarui `docs/api.md` di commit yang sama.
