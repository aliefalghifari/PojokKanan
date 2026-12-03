# Progress

Catatan status implementasi. Perbarui file ini setiap menyelesaikan satu unit kerja yang bisa diverifikasi; jangan menunggu sampai akhir fase.

**Terakhir diperbarui:** 3 Desember 2026
**Fase:** Auth inti + panel admin akun selesai — login, sesi cookie, ganti password, kelola akun, audit log

---

## Ringkasan status

| Area | Status | Verifikasi |
|------|--------|-----------|
| Struktur repo (frontend/backend/docs/requirements) | Selesai | Direktori + dokumentasi |
| Aturan agent (`AGENTS.md`) | Selesai | 25 aturan, dibaca otomatis |
| PRD & dokumen teknis v0.2 | Selesai | `docs/prd.md`, `architecture.md`, `api.md`, `decisions.md` |
| Repo git + remote | Selesai | `origin/main` aktif, tree bersih |
| Backend workspace Rust | Selesai | `cargo check`, `clippy`, `test` lolos |
| Frontend Next.js | Selesai | `tsc`, `eslint`, `next build` lolos |
| `sqlx-cli` | Selesai | v0.9.1 terpasang di `~/.cargo/bin` |
| Database | Selesai | Postgres 16.15 lokal (port 5433) + Supabase Cloud Postgres 17.12 (Singapore) |
| Migrasi `0001` | Selesai | Terpasang di lokal dan Supabase |
| Rancangan skema database | Selesai | `docs/database.md` — 16 tabel |
| Migrasi `0002`/`0003` | Selesai | `sqlx migrate info`: 3/installed di lokal dan Supabase |
| Uji invariant skema | Selesai | `backend/tests/schema_invariants.sql` — 18 pemeriksaan lolos di lokal dan Supabase |
| Koneksi Supabase | Selesai | Session pooler Singapore; RLS 16/16; `anon`/`authenticated` tanpa grant |
| Auth endpoint (login/sesi) | Selesai | 5 endpoint, 40+ test lolos, smoke test lokal |
| Halaman auth frontend | Selesai | Login, ganti password, redirect sesi; `tsc`, `lint`, `build` lolos |
| Panel admin (akun & audit) | Selesai | 7 endpoint + halaman `/admin`; test otorisasi & rule lolos |
| CRUD data akademik | **Belum** | — |
| Panel broadcast | **Belum** | — |

---

## Yang sudah dibangun

### Backend

```
backend/
├── Cargo.toml                      # workspace: crates/api, crates/core, crates/store
├── .env.example
├── migrations/
│   ├── 0001_init.sql               # auth, sesi, workspace, audit (5 tabel)
│   ├── 0002_announcements.sql      # broadcast + status baca (2 tabel)
│   └── 0003_academic.sql           # inti akademik (9 tabel)
├── crates/core/                    # domain, tanpa HTTP/SQL
│   └── src/{lib,error,password,session,user,auth,admin,login_limiter}.rs
├── crates/store/                   # repository PostgreSQL (satu-satunya SQL)
│   ├── src/{lib,auth,admin}.rs
│   └── tests/{auth_repository,admin_repository}.rs  # butuh TEST_DATABASE_URL
├── crates/api/                     # lapisan HTTP
│   └── src/
│       ├── lib.rs                  # build_router + CORS + TraceLayer
│       ├── main.rs                 # bootstrap, lazy pool, ConnectInfo, graceful shutdown
│       ├── config.rs               # env + validasi cookie
│       ├── state.rs                # AppState + AuthService + AdminService
│       ├── error.rs                # ApiError -> envelope + DomainError mapping
│       ├── middleware.rs           # origin guard non-GET
│       ├── cookies.rs              # baca/tulis cookie sesi
│       ├── extract.rs              # CurrentSession, FullSession, AdminSession, ClientContext
│       ├── routes/{auth,admin,health}.rs
│       └── bin/create_admin.rs
├── crates/api/tests/{auth,admin,health}.rs
└── tests/schema_invariants.sql    # uji constraint (psql, rollback)
```

Endpoint aktif:

| Method | Path | Perilaku |
|--------|------|----------|
| GET | `/api/v1/health` | `200` tanpa database |
| GET | `/api/v1/health/db` | `200` bila DB hidup, `503 SERVICE_UNAVAILABLE` bila tidak |
| POST | `/api/v1/auth/login` | Set cookie `HttpOnly`; gagal selalu `401` generik; lockout → `429` |
| GET | `/api/v1/auth/me` | Profil aman, termasuk `must_change_password` dan `timezone` |
| POST | `/api/v1/auth/logout` | Cabut sesi saat ini, `204` + cookie dikosongkan |
| POST | `/api/v1/auth/logout-all` | Cabut seluruh sesi pengguna, `204` |
| POST | `/api/v1/auth/change-password` | Verifikasi password lama, cabut semua sesi, terbitkan sesi penuh |
| GET | `/api/v1/admin/users` | Daftar akun tanpa hash/token |
| POST | `/api/v1/admin/users` | Buat akun; password sementara 20 karakter tampil sekali, `201` |
| PATCH | `/api/v1/admin/users/{id}/role` | Ubah peran; cabut seluruh sesi target |
| POST | `/api/v1/admin/users/{id}/reset-password` | Password sementara baru; cabut seluruh sesi target |
| POST | `/api/v1/admin/users/{id}/disable` | Nonaktifkan akun; cabut sesi; tolak admin terakhir |
| POST | `/api/v1/admin/users/{id}/enable` | Aktifkan kembali akun |
| GET | `/api/v1/admin/audit-logs` | Audit dengan filter aktor/aksi/timestamp dan limit |
| POST | `/api/v1/*` tanpa `Origin` | `403 FORBIDDEN` |

Aturan auth yang sudah ditegakkan:

- Argon2id `m=19456, t=2, p=1`, salt 16 byte, rehash otomatis saat login bila parameter usang.
- Token sesi 32 byte CSPRNG; database hanya menyimpan SHA-256; perbandingan konstan-waktu.
- Sesi `scope=password_change` (15 menit) hanya boleh `me`, `logout`, `logout-all`, `change-password`.
- Rate limit in-memory per email (5 gagal → 1 menit, eskalasi 5/15/60) dan per IP (10 gagal → 5 menit, eskalasi 15/60); email tidak dikenal kena ambang sama.
- Lockout persisten `users.failed_attempts`/`locked_until` sebagai lapisan kedua.
- Dummy hash diverifikasi untuk email tidak dikenal agar waktu respons setara.
- Ganti password mencabut semua sesi lalu membuat sesi penuh baru.
- `audit_logs` mencatat `user.password_change`.

Aturan admin yang sudah ditegakkan:

- `/admin/*` hanya untuk sesi penuh dengan `role = admin` dari baris `users`; sesi `password_change` → `403 PASSWORD_CHANGE_REQUIRED`, pengguna biasa → `403 FORBIDDEN`.
- Password sementara 20 karakter dari CSPRNG, hanya hash Argon2id yang disimpan, plaintext dikembalikan sekali; berlaku 72 jam.
- Buat akun sekaligus membuat workspace personal + membership `owner`; duplikat email → `409`, email tidak valid → `400`.
- Ubah peran, reset password, dan nonaktifkan mencabut seluruh sesi target dalam transaksi yang sama dengan perubahan data dan audit.
- Admin aktif terakhir tidak bisa diturunkan atau dinonaktifkan (`SELECT ... FOR UPDATE`, `422 RULE_VIOLATION`).
- Audit mencatat `user.create`, `user.role_change`, `user.password_reset`, `user.disable`, `user.enable` tanpa hash atau password.

### Skema database (16 tabel aplikasi)

| Kelompok | Migrasi | Tabel |
|---|---|---|
| Auth & admin | `0001` | `users`, `sessions`, `workspaces`, `workspace_memberships`, `audit_logs` |
| Broadcast | `0002` | `announcements`, `announcement_reads` |
| Akademik | `0003` | `courses`, `class_schedules`, `schedule_changes`, `assignments`, `drive_resources`, `syllabi`, `learning_outcomes`, `syllabus_topics`, `topic_learning_outcomes` |

Keputusan skema terkunci (detail di `docs/database.md`, entri D-011 s.d. D-016 di `decisions.md`):

- RPS **1:1 dengan course**, tanpa versi.
- Deadline **tanggal wajib + jam opsional**; tanpa jam = 23:59 lokal.
- Status tugas **4 nilai tersimpan**; `terlewat` dihitung, bukan disimpan.
- **Tanpa riwayat status**; cukup `status_changed_at` dan `completed_at`.
- Pengumpulan tugas **hanya timestamp**, tanpa tautan bukti.
- Perubahan jadwal **satu tanggal**, append-only, pembatalan = record baru.
- Isolasi tenant via `unique (id, workspace_id)` + FK komposit.
- `schedule_changes` menolak `UPDATE` lewat trigger.
- Tabel yang sengaja belum dibuat: `reminders`, `assignment_status_events`, kolom versi RPS.

### Database

Dua target, keduanya menerima migrasi yang sama:

**Supabase Cloud (default di `.env`)** — project Singapore, PostgreSQL 17.12, session pooler. Sudah berisi 16 tabel aplikasi, RLS aktif 16/16, dan role `anon`/`authenticated` tidak punya grant apa pun. URL menyertakan `sslmode=require`.

**Postgres lokal (alternatif dev)** — cluster khusus di port 5433, tidak mengganggu Postgres sistem di 5432:

```
Data:  ~/.local/share/akademik-dev/pgdata
Socket: ~/.local/share/akademik-dev/run
Port:  5433
DB:    akademik_dev
URL:   postgres://potato@127.0.0.1:5433/akademik_dev
```

`backend/.env` menunjuk ke Supabase; URL lokal disimpan sebagai komentar di file yang sama. Jangan commit `.env`.

### Frontend

```
frontend/
├── app/{layout,page}.tsx, globals.css
├── app/(auth)/{login,ganti-password}/page.tsx
├── app/dashboard/page.tsx
├── app/admin/page.tsx
├── components/{auth,admin,marketing,ui}/…
├── lib/{api,admin-messages,auth-messages,session,validation}.ts
├── next.config.ts, tsconfig.json, next-env.d.ts
├── eslint.config.mjs, postcss.config.mjs
├── package.json, package-lock.json
└── .env.example
```

- Halaman status memanggil `/api/v1/health` dari server (SSR).
- `/login` dan `/ganti-password` memakai form client dengan validasi Zod; redirect otomatis berdasarkan `must_change_password`.
- `/dashboard` menampilkan profil sesi dan tautan panel admin untuk peran admin.
- `/admin` memuat akun dan 20 audit terbaru lewat SSR dengan cookie diteruskan ke API; aksi kelola akun berjalan di client lalu `router.refresh()`.
- Password sementara ditampilkan sekali di panel peringatan dengan tombol salin; tidak pernah dikirim ulang.
- `lib/api.ts`: `ApiRequestError`, `apiFetch` dengan `credentials: "include"`, tipe auth dan admin.
- `lib/session.ts`: `getSessionUser` dan `serverApiFetch` meneruskan cookie dari Server Component.
- Tailwind 4 dengan token warna light/dark (`@theme inline`).

---

## Versi terpasang

### Backend

`axum 0.8.9` · `tokio 1.54.1` · `sqlx 0.9.1` · `tower-http 0.7.1` · `argon2 0.6.0` · `async-trait 0.1.89` · `rand 0.10.4` · `sha2 0.11.3` · `hex 0.4.3` · `rpassword 7.5.5` · `chrono 0.4.42` · `uuid 1.29.3` · `tracing 0.1.41` · `thiserror 2.0.21` · `anyhow 1.0.105`

Tools: `sqlx-cli 0.9.1` · `PostgreSQL 16.15`

### Frontend

`next 16.4.6` · `react 19.3.1` · `typescript 5.9.3` · `tailwindcss 4.3.5` · `eslint 10.16.0` · `zod 4.6.7`

---

## Hasil verifikasi

| Perintah | Hasil |
|----------|-------|
| `cargo fmt --check` | lolos |
| `cargo clippy --workspace --all-targets -- -D warnings` | lolos |
| `cargo test --workspace` | 41 lolos (16 unit core, 22 test API, 3 integrasi store) |
| `cargo test -p academic-store` dengan `TEST_DATABASE_URL` lokal | 3 test repository PostgreSQL lolos (auth + admin) |
| Smoke test auth (server lokal + curl) | login salah `401`, login `200` + cookie, `me` `200`, ganti password mencabut cookie lama, logout `204` |
| Smoke test admin (server lokal + curl) | buat akun `201` + password 20 karakter, daftar aman, demote admin terakhir `422`, disable mencabut sesi, audit terisi |
| Smoke test SSR `/admin` | `200`, daftar akun + audit tampil, tanpa hash/password di HTML |
| `sqlx migrate run` | 3 migrasi terpasang |
| `sqlx migrate info` | `1/installed`, `2/installed`, `3/installed` |
| Uji invariant `psql` (`backend/tests/schema_invariants.sql`) | 18 pemeriksaan lolos di lokal **dan** Supabase |
| `GET /health/db` dengan DB lokal | `200 {"status":"ok","database":"ok"}` |
| `GET /health/db` dengan Supabase | `200 {"status":"ok","database":"ok"}` |
| RLS Supabase | aktif di 16/16 tabel |
| Grant `anon`/`authenticated` di Supabase | kosong (0 baris) |
| `npx tsc --noEmit` | lolos (3 Des) |
| `npm run lint` | lolos (3 Des) |
| `npm run build` | lolos, `/admin` dan `/dashboard` dinamis (3 Des) |

Uji invariant mencakup: FK komposit menolak course workspace lain, `completed_at` konsisten dengan status, `UPDATE schedule_changes` ditolak trigger, `cancellation` tanpa jam baru, `extra_session` tanpa jadwal, `audience` selain `all` ditolak, baca pengumuman idempoten, RPS unik per course, `drive_resources` tepat satu induk, `archived_at` konsisten, trigger `updated_at` bekerja.

---

## Catatan teknis penting

1. **Argon2 0.6** memakai `hash_password_with_salt(password, salt_bytes)`; salt 16 byte mentah, bukan `SaltString`. `PasswordHash` diimpor dari `argon2::password_hash::phc`.
2. **sqlx 0.9** mengekspor `PgPoolOptions` dari `sqlx::postgres`, bukan root crate.
3. **Koneksi lazy** — server start walau DB mati; kegagalan DB baru terlihat di `/health/db`.
4. **`statement_cache_capacity(0)`** selalu dipakai agar aman terhadap transaction pooler Supabase (port 6543).
5. **`default-run = "api"`** ditambahkan karena crate punya dua binary; `cargo run -p api` valid.
6. **Origin guard ketat** — request non-GET tanpa `Origin`/`Referer` yang cocok ditolak. Uji manual: `curl -H 'Origin: http://localhost:3000'`.
7. **Next.js mengubah `tsconfig.json`** saat build: `jsx` menjadi `react-jsx` dan `include` menambah `.next/dev/types/**/*.ts`. Wajar, bukan kesalahan.
8. **`.env` backend** menunjuk ke Supabase dengan `sslmode=require`, permission `600`. URL lokal ada sebagai komentar. `.gitignore` mengecualikan `.env*` kecuali contoh. Jangan commit kredensial.
9. **Repo git sudah ada** — remote `github.com/aliefalghifari/PojokKanan`, branch `main` sudah di-push.
10. **Supabase aktif** — project Singapore (Postgres 17.12), session pooler. Migrasi `0001`–`0003` sudah diterapkan dan `_sqlx_migrations` berisi 3 baris `success`.
11. **Selalu pakai pooler untuk Supabase.** Direct host `db.<ref>.supabase.co` bisa IPv6-only; session pooler IPv4 dan kompatibel dengan mesin dev.
12. **Postgres lokal tetap tersedia** di port 5433 sebagai alternatif dev offline. Start/stop ada di `docs/development.md`.
13. **`sqlx-cli` sudah terpasang** (`cargo install sqlx-cli --no-default-features --features postgres,rustls`). Tidak perlu diulang.
14. **`set_updated_at()` dibuat di `0002`** dan dipakai trigger di `0003`; urutan migrasi tidak boleh diubah.
15. **Nama constraint otomatis** dari Postgres (`assignments_check`, dst.). Uji memeriksa jenis error (“violates check constraint”), bukan nama constraint.
16. **Tabel `_sqlx_migrations`** ikut terhitung; total 17 tabel di `information_schema`, 16 di antaranya tabel aplikasi.
17. **Belum ada query `sqlx::query!`** sehingga belum perlu `cargo sqlx prepare` / offline data.
18. **Satu project Supabase dipakai untuk dev sekarang.** Pisahkan project staging/produksi sebelum ada data nyata; jangan jalankan `migrate reset` di project ini.
19. **Crate baru `store`** memuat seluruh SQL repository. `core` hanya trait, `api` hanya HTTP. Jangan menaruh query di handler.
20. **Login limiter in-memory** (`core::login_limiter`) hilang saat restart dan tidak cocok untuk multi-instance tanpa penyimpanan bersama. Lockout persisten di `users` tetap menjadi lapisan kedua.
21. **Sesi `password_change` 15 menit**; `SESSION_TTL_HOURS` hanya untuk sesi penuh. Cookie `Max-Age` dihitung dari TTL sesi yang diterbitkan.
22. **`ClientContext` memakai `ConnectInfo`** untuk IP; header `X-Forwarded-For` hanya fallback saat `ConnectInfo` tidak ada (mis. test). Bila API di belakang reverse proxy, pastikan konfigurasi proxy benar.
23. **Test repository dilewati** bila `TEST_DATABASE_URL` tidak diisi. Untuk menjalankannya terhadap cluster lokal: `TEST_DATABASE_URL=postgres://potato@127.0.0.1:5433/akademik_dev cargo test -p academic-store`.
24. **`chrono` ditambahkan** ke `core`, `store`, dan `api`; `sqlx` memakai fitur `chrono` dan `json`. Timestamp di respons memakai RFC 3339 UTC.
25. **Admin terakhir dicek dengan `SELECT ... FOR UPDATE`** pada baris target, di dalam transaksi yang sama dengan update. Ini mencegah dua admin saling menurunkan sampai tersisa nol admin aktif.
26. **Perubahan peran mencabut seluruh sesi target.** Bila admin mengubah perannya sendiri, request tetap `200` tetapi sesinya ikut dicabut; request berikutnya `401`.
27. **`serverApiFetch`** meneruskan cookie dari Server Component ke API. Dipakai `/admin` agar data awal dirender SSR tanpa membuka akses API ke browser.
28. **Tabel admin memakai props server + `router.refresh()`**, bukan state lokal yang disinkronkan lewat effect. Aturan ESLint `react-hooks/set-state-in-effect` menolak pola sinkronisasi props di effect.

---

## Cara melanjutkan dari kondisi ini

```bash
# 1. Database: .env sudah menunjuk Supabase (sslmode=require).
#    Untuk dev offline, nyalakan cluster lokal dan override DATABASE_URL:
PGBIN=/usr/lib/postgresql/16/bin
$PGBIN/pg_ctl -D "$HOME/.local/share/akademik-dev/pgdata" \
  -l "$HOME/.local/share/akademik-dev/postgres.log" \
  -o "-p 5433 -k $HOME/.local/share/akademik-dev/run -c listen_addresses=127.0.0.1" start

# 2. Pastikan migrasi terpasang dan invariant utuh
cd backend
set -a; . ./.env; set +a
# alternatif lokal: export DATABASE_URL=postgres://potato@127.0.0.1:5433/akademik_dev
sqlx migrate info
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f tests/schema_invariants.sql

# 3. Jalankan backend
cargo run -p api              # http://127.0.0.1:8080

# 4. Buat admin pertama (password diminta interaktif)
cargo run -p api --bin create-admin -- --email admin@example.com

# 5. Frontend
cd ../frontend
cp .env.example .env.local
npm install
npm run dev                   # http://localhost:3000
```

Auth inti dan panel admin akun sudah selesai dan diuji terhadap Postgres lokal. Langkah berikutnya adalah endpoint/pengguna broadcast, lalu CRUD akademik. Hindari `sqlx migrate reset` / `DROP` di project cloud.

---

## Pekerjaan berikutnya (urutan yang disarankan)

1. ~~**Auth inti**~~ — selesai: 5 endpoint, sesi cookie, rate limit, dummy hash, rehash Argon2id.
2. ~~**Halaman login**~~ — selesai: form login, error generik, redirect `must_change_password`, halaman ganti password.
3. ~~**Admin akun**~~ — selesai: 7 endpoint, password sementara sekali tampil, ubah peran, reset, disable/enable, audit, proteksi admin terakhir, halaman `/admin`.
4. **Broadcast** — endpoint pengguna + panel admin, tampil di dashboard.
5. **CRUD akademik** — course, schedule, assignment, schedule change (append-only), RPS/CPMK/topik, drive resource.
6. **Dashboard** — tugas terdekat, terlambat, jadwal berikutnya, perubahan terbaru, pengumuman.
7. **Operasional Supabase** — pisahkan project staging/produksi, prosedur aktivasi auto-pause, backup/restore, rotasi kredensial.
8. **Infrastruktur** — CI (fmt/clippy/test + lint/build).

---

## Risiko yang masih terbuka

| Risiko | Catatan |
|--------|---------|
| Satu project Supabase untuk dev dan produksi | Belum ada pemisahan staging; data uji dan data nyata bisa bercampur bila dipakai langsung |
| Database dev di direktori home | Hilang bila direktori dihapus; tidak untuk produksi |
| Rate limiter login in-memory | Hilang saat restart dan tidak cocok multi-instance tanpa penyimpanan bersama; lockout persisten di database tetap ada |
| Supabase auto-pause | Tier gratis bisa pause saat idle; perlu prosedur aktivasi |
| Kredensial dev di `.env` | Permission `600` dan gitignored; rotasi lewat dashboard bila bocor |

---

## Log

| Tanggal | Perubahan |
|---------|-----------|
| 1 Des 2026 | Scaffold awal: workspace Rust (core+api), migrasi 0001, Next.js 16, dokumen v0.2, verifikasi build/test |
| 2 Des 2026 | Rancangan skema: 6 keputusan produk, 16 tabel, SQL `0002`/`0003`; ditambahkan `docs/database.md` |
| 2 Des 2026 | `.env` dibuat dengan session pooler; encoding password + `sslmode=require`; koneksi diuji, gagal |
| 2 Des 2026 | Sesi A: `sqlx-cli` 0.9.1 terpasang; cluster Postgres dev (5433) dibuat; `0002`/`0003` ditulis dan diterapkan; 18 pemeriksaan invariant lolos di lokal; D-011..D-016 dicatat; dokumen disinkronkan |
| 2 Des 2026 | Supabase Singapore terhubung (Postgres 17.12); migrasi `0001`–`0003` diterapkan ke cloud; invariant lolos, RLS 16/16, grant `anon`/`authenticated` kosong; `/health/db` 200 |
| 2 Des 2026 | Auth inti: crate `store`, service auth di `core`, 5 endpoint `/auth/*`, cookie `HttpOnly`, sesi `password_change`, limiter per email/IP, lockout persisten, dummy hash, rehash; 29 test + smoke test lokal lolos; D-018/D-019 dicatat |
| 3 Des 2026 | Frontend auth: halaman login, ganti password, dashboard sesi, API client; `tsc`/`lint`/`build` lolos |
| 3 Des 2026 | Admin akun: service/repo admin, 7 endpoint `/admin/*`, password sementara 20 karakter, proteksi admin terakhir dengan row lock, audit, halaman `/admin`; 41 test + smoke test API/SSR lolos; D-020 dicatat |
