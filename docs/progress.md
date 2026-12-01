# Progress

Catatan status implementasi. Perbarui file ini setiap menyelesaikan satu unit kerja yang bisa diverifikasi; jangan menunggu sampai akhir fase.

**Terakhir diperbarui:** 2 Desember 2026
**Fase:** Rancangan skema database selesai — siap menulis migrasi `0002`/`0003`

---

## Ringkasan status

| Area | Status | Verifikasi |
|------|--------|-----------|
| Struktur repo (frontend/backend/docs/requirements) | Selesai | Direktori + dokumentasi |
| Aturan agent (`AGENTS.md`) | Selesai | 25 aturan, dibaca otomatis |
| PRD & dokumen teknis v0.2 | Selesai | `docs/prd.md`, `architecture.md`, `api.md`, `decisions.md` |
| Backend workspace Rust | Selesai | `cargo check`, `clippy`, `test` lolos |
| Frontend Next.js | Selesai | `tsc`, `eslint`, `next build` lolos |
| Migrasi awal database (`0001`) | Selesai (belum dijalankan) | SQL tersedia; database belum tersedia |
| Rancangan skema database | Selesai | `docs/database.md` — 16 tabel, SQL `0002`/`0003` disusun |
| Koneksi Supabase | **Tertunda** | Session pooler terjangkau; autentikasi password gagal |
| Migrasi `0002`/`0003` | **Belum** | File migrasi belum dibuat |
| Auth endpoint (login/sesi) | **Belum** | — |
| CRUD data akademik | **Belum** | — |
| Panel admin & broadcast | **Belum** | — |

---

## Yang sudah dibangun

### Backend

```
backend/
├── Cargo.toml                      # workspace: crates/api, crates/core
├── .env.example
├── migrations/0001_init.sql
├── crates/core/                    # domain, tanpa HTTP
│   └── src/{lib,error,password,session,user}.rs
├── crates/api/                     # lapisan HTTP
│   └── src/
│       ├── lib.rs                  # build_router + CORS + TraceLayer
│       ├── main.rs                 # bootstrap, lazy pool, graceful shutdown
│       ├── config.rs               # env + validasi
│       ├── state.rs                # AppState
│       ├── error.rs                # ApiError -> envelope
│       ├── middleware.rs           # origin guard non-GET
│       ├── routes/health.rs
│       └── bin/create_admin.rs
└── crates/api/tests/health.rs
```

Endpoint aktif:

| Method | Path | Perilaku |
|--------|------|----------|
| GET | `/api/v1/health` | `200` tanpa database |
| GET | `/api/v1/health/db` | `200` bila DB hidup, `503 SERVICE_UNAVAILABLE` bila tidak |
| POST | `/api/v1/*` tanpa `Origin` | `403 FORBIDDEN` |

Skema database (`migrations/0001_init.sql`):

- `users` — email `citext` unik, `password_hash` PHC, `role` admin/user, status, timezone, `must_change_password`, `temp_password_expires_at`, penghitung gagal login.
- `sessions` — `token_hash bytea`, scope `full`/`password_change`, expiry, revocation.
- `workspaces` — satu workspace personal per owner (unique partial index).
- `workspace_memberships` — disiapkan untuk fase kelas.
- `audit_logs` — aktor, aksi, target, metadata JSONB.
- RLS deny-all di semua tabel + revoke role `anon`/`authenticated` (dibungkus `DO` agar tetap jalan di Postgres lokal).

### Frontend

```
frontend/
├── app/{layout,page}.tsx, globals.css
├── lib/api.ts
├── next.config.ts, tsconfig.json, next-env.d.ts
├── eslint.config.mjs, postcss.config.mjs
├── package.json, package-lock.json
└── .env.example
```

- Halaman status memanggil `/api/v1/health` dari server (SSR) dan menampilkan kondisi API.
- `lib/api.ts`: `ApiRequestError`, `apiFetch` dengan `credentials: "include"`, pemilihan base URL server vs browser.
- Tailwind 4 dengan token warna light/dark (`@theme inline`).

### Rancangan skema database (2 Des 2026)

Rancangan lengkap beserta SQL ada di `docs/database.md`. Ringkasnya:

- **16 tabel** total: 5 auth/admin (sudah ada), 2 broadcast (`0002`), 9 akademik (`0003`).
- Keputusan terkunci:
  - RPS **1:1 dengan course** (`syllabi.course_id unique`), tanpa versi.
  - Deadline **tanggal wajib + jam opsional**; tanpa jam berarti 23:59 waktu lokal.
  - Status tugas **4 nilai** (`belum_mulai`, `dikerjakan`, `siap`, `dikumpulkan`); `terlewat` dihitung, bukan disimpan.
  - **Tanpa riwayat status** tugas; cukup `status_changed_at` dan `completed_at`.
  - Pengumpulan tugas **hanya timestamp**, tanpa tautan bukti.
  - Perubahan jadwal **satu tanggal**, append-only dengan record pembatalan.
- Isolasi tenant ditegakkan DB lewat `unique (id, workspace_id)` + FK komposit, bukan hanya filter kode.
- `schedule_changes` menolak `UPDATE` lewat trigger; `completed_at` dijaga CHECK invariant.
- Tabel yang sengaja belum dibuat: `reminders`, `assignment_status_events`, kolom versi RPS.

---

## Versi terpasang

### Backend

`axum 0.8.9` · `tokio 1.54.1` · `sqlx 0.9.1` · `tower-http 0.7.1` · `argon2 0.6.0` · `rand 0.10.4` · `sha2 0.11.3` · `hex 0.4.3` · `rpassword 7.5.5` · `uuid 1.29.3` · `tracing 0.1.41` · `thiserror 2.0.21` · `anyhow 1.0.105`

### Frontend

`next 16.4.6` · `react 19.3.1` · `typescript 5.9.3` · `tailwindcss 4.3.5` · `eslint 10.16.0` · `zod 4.6.7`

---

## Hasil verifikasi

| Perintah | Hasil |
|----------|-------|
| `cargo fmt --check` | lolos |
| `cargo clippy --workspace --all-targets -- -D warnings` | lolos |
| `cargo test --workspace` | 9 lolos (7 unit core, 2 test router) |
| `npx tsc --noEmit` | lolos |
| `npm run lint` | lolos |
| `npm run build` | lolos, route `/` dinamis |
| Smoke test runtime | `/health` 200; POST tanpa Origin 403; `/health/db` 503; halaman depan 200 dan menampilkan “API terhubung” |

---

## Catatan teknis penting

1. **Argon2 0.6** memakai `hash_password_with_salt(password, salt_bytes)`; salt berupa 16 byte mentah, bukan `SaltString`. `PasswordHash` diimpor dari `argon2::password_hash::phc`.
2. **sqlx 0.9** mengekspor `PgPoolOptions` dari `sqlx::postgres`, bukan root crate.
3. **Koneksi lazy** — server start walau DB mati; kegagalan DB baru terlihat di `/health/db`.
4. **`statement_cache_capacity(0)`** selalu dipakai agar aman terhadap transaction pooler Supabase (port 6543).
5. **`default-run = "api"`** ditambahkan karena crate punya dua binary; `cargo run -p api` sekarang valid.
6. **Origin guard ketat** — request non-GET tanpa `Origin`/`Referer` yang cocok ditolak. Untuk uji manual pakai `curl -H 'Origin: http://localhost:3000'`.
7. **Next.js mengubah `tsconfig.json`** saat build: `jsx` menjadi `react-jsx` dan `include` menambah `.next/dev/types/**/*.ts`. Perubahan ini wajar, bukan kesalahan.
8. **`.env` sudah dibuat** (permission `600`) tetapi belum berisi kredensial valid; `.gitignore` sudah mengecualikan `.env*` kecuali contoh.
9. **Belum ada repo git** — `git init` belum dijalankan.
10. **Direct connection Supabase IPv6-only.** Host `db.<ref>.supabase.co` hanya punya AAAA; mesin dev tidak punya IPv6 global maupun default route, sehingga koneksi gagal. Solusi: **session pooler** (`aws-0-<region>.pooler.supabase.com:5432`, user `postgres.<ref>`) yang IPv4.
11. **Password Supabase mengandung karakter khusus.** Password yang di-generate bisa memuat `[` dan `]`; di URL harus di-encode menjadi `%5B`/`%5D`. `.env` sudah diperbaiki dan `sslmode=require` ditambahkan, permission `600`.
12. **Autentikasi database belum berhasil.** Tenant dan region valid (dibuktikan dengan membandingkan project ref fiktif), tetapi password ditolak. Project ref dan password tidak pernah ditulis ke log atau dokumen.
13. **Region project: `ap-northeast-1` (Tokyo).** Latency ±60–80 ms dari Indonesia; Singapore ±20–30 ms. Region tidak bisa dipindah, harus project baru. Database masih kosong, jadi masih murah untuk pindah.
14. **Kredensial tidak disimpan sementara ini.** `.env` ada tetapi password belum diisi; backend tetap bisa start, hanya `/health/db` yang `503`.
15. **`sqlx-cli` belum terpasang** di mesin dev; perlu `cargo install sqlx-cli --no-default-features --features postgres,rustls` sebelum `sqlx migrate run`.

---

## Cara melanjutkan dari kondisi ini

```bash
# 1. Pasang sqlx-cli (belum terpasang di mesin dev)
cargo install sqlx-cli --no-default-features --features postgres,rustls

# 2. Siapkan kredensial (pilih salah satu)
#    a) isi DATABASE_URL lengkap di backend/.env (permission 600), atau
#    b) simpan di password manager lalu: export DATABASE_URL="$(pass show ...)"
#    Gunakan session pooler: aws-0-<region>.pooler.supabase.com:5432, user postgres.<ref>

# 3. Buat file migrasi 0002/0003 dari docs/database.md, lalu:
cd backend
sqlx migrate run
sqlx migrate info

# 4. Jalankan backend
cargo run -p api              # http://127.0.0.1:8080

# 5. Buat admin pertama (password diminta interaktif)
cargo run -p api --bin create-admin -- --email admin@example.com

# 6. Siapkan frontend
cd ../frontend
cp .env.example .env.local
npm install
npm run dev                   # http://localhost:3000
```

Jika database belum tersedia atau kredensial belum valid, backend tetap bisa dijalankan untuk memeriksa `/health`; hanya `/health/db` yang gagal. Migrasi tidak bisa dijalankan sebelum autentikasi database berhasil.

---

## Pekerjaan berikutnya (urutan yang disarankan)

1. **Migrasi `0002`/`0003`** — buat file dari SQL di `docs/database.md`, selesaikan kredensial Supabase, jalankan `sqlx migrate run`, lalu uji isolasi lintas workspace (FK komposit) dan invariant `completed_at`.
2. **Auth inti** — `POST /auth/login`, `POST /auth/logout`, `GET /auth/me`, `POST /auth/change-password`.
   Termasuk: set/clear cookie, sesi `scope=password_change`, rate limit, dummy hash untuk email tidak dikenal.
3. **Halaman login** — form, penanganan error generik, redirect bila `must_change_password`.
4. **Admin** — daftar akun, buat akun (+ password sementara sekali tampil), ubah peran, reset password, nonaktifkan; semua menulis `audit_logs`.
5. **Broadcast** — panel admin di atas tabel yang sudah dirancang, tampil di dashboard.
6. **CRUD akademik** — course, schedule, assignment, schedule change (append-only), RPS/topik.
7. **Dashboard** — tugas terdekat, terlambat, jadwal berikutnya, perubahan terbaru, pengumuman.
8. **Infrastruktur** — `git init`, CI (fmt/clippy/test + lint/build), backup/restore.

---

## Risiko yang masih terbuka

| Risiko | Catatan |
|--------|---------|
| Database belum terhubung | Migrasi belum pernah dijalankan; SQL belum teruji terhadap Postgres nyata |
| Kredensial database belum valid | Password ditolak saat uji koneksi; perlu reset password dari dashboard sebelum migrasi |
| Region database di Tokyo | Latency lebih tinggi dari Indonesia; pindah region hanya bisa dengan project baru |
| Auth belum diimplementasikan | Aturan keamanan sudah tertulis, belum ada kode yang menegakkannya |
| Supabase auto-pause | Tier gratis bisa pause saat idle; perlu prosedur aktivasi |
| Belum ada git | Belum ada riwayat perubahan; `git init` disarankan sebelum iterasi berikutnya |

---

## Log

| Tanggal | Perubahan |
|---------|-----------|
| 1 Des 2026 | Scaffold awal: workspace Rust (core+api), migrasi 0001, Next.js 16, dokumen v0.2, verifikasi build/test |
| 2 Des 2026 | Rancangan skema: 6 keputusan produk, 16 tabel, SQL `0002`/`0003`; ditambahkan `docs/database.md` dan tautan di `docs/README.md` |
| 2 Des 2026 | `.env` dibuat dengan session pooler; encoding password + `sslmode=require` diperbaiki; koneksi diuji, autentikasi password masih gagal |
