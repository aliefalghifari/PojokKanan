# PojokKanan — Academic Hub

Repositori proyek Academic Hub. Struktur dipisah per tanggung jawab agar frontend, backend, dokumentasi, dan daftar dependensi tidak saling bercampur.

## Peta direktori

```
PojokKanan/
├── AGENTS.md     # Aturan operasional untuk agent (baca ini dulu)
├── frontend/     # Next.js 16 (TypeScript, App Router, Tailwind 4)
├── backend/      # Rust workspace (Axum + sqlx) + migrasi
├── docs/         # PRD, arsitektur, kontrak API, panduan dev, decision log
└── requirements/ # Inventaris dependensi & kebijakan versi
```

| Folder | Isi | Status |
|--------|-----|--------|
| `frontend/` | Halaman status + klien API | Scaffold jalan (`npm run build` lolos) |
| `backend/` | `crates/api`, `crates/core`, migrasi awal | Scaffold jalan (`/health` lolos, test lolos) |
| `docs/` | Dokumentasi | Terisi versi 0.2 |
| `requirements/` | Daftar paket & versi | Sinkron dengan manifest |

## Dokumen kunci

- `docs/prd.md` — ruang lingkup produk dan prioritas
- `docs/progress.md` — status implementasi dan langkah berikutnya
- `docs/architecture.md` — batas komponen, auth, cookie/CORS
- `docs/api.md` — kontrak HTTP
- `docs/decisions.md` — keputusan teknis dan alasannya
- `AGENTS.md` — aturan operasional yang mengikat implementasi

## Ringkasan keputusan

- **Stack:** Next.js + Rust (Axum) + PostgreSQL.
- **Database:** PostgreSQL. Development bisa memakai Supabase Cloud (project Singapore) atau Postgres lokal; staging/produksi memakai Supabase (Postgres saja, bukan Supabase Auth).
- **Auth:** kustom di Rust, Argon2id, sesi cookie.
- **Pengguna:** beberapa akun skala kecil, peran `admin` dan `user`.
- **Broadcast:** admin → semua pengguna, dalam aplikasi.
- **Deployment:** `app.domain.com` + `api.domain.com`.

## Yang sudah ada

**Backend**

- Workspace Cargo: `crates/core` (domain, Argon2id, token sesi) dan `crates/api` (HTTP).
- `GET /api/v1/health` dan `GET /api/v1/health/db`.
- CORS origin eksplisit + middleware pemeriksa `Origin` untuk request non-GET.
- Migrasi `0001_init.sql`–`0003_academic.sql`: auth/admin, broadcast, dan 9 tabel akademik; isolasi tenant via FK komposit; RLS deny-all.
- Binary `create-admin` (password diminta interaktif).
- Test: unit hash/sesi + test router (health, penolakan origin).

**Frontend**

- Next.js 16 App Router, TypeScript strict, Tailwind 4 dengan token warna light/dark.
- Halaman status yang memanggil `/api/v1/health` dari server.
- Klien API dengan penanganan envelope error dan `credentials: "include"`.

## Menjalankan

```bash
cd backend && cp .env.example .env      # isi DATABASE_URL
sqlx migrate run                        # setelah database tersedia
cargo run -p api                        # http://127.0.0.1:8080

cd frontend && cp .env.example .env.local
npm install && npm run dev              # http://localhost:3000
```

Tanpa Supabase, dev memakai Postgres lokal (lihat `docs/development.md` untuk cluster port 5433):

```bash
export DATABASE_URL=postgres://potato@127.0.0.1:5433/akademik_dev
```

## Langkah berikutnya

1. Endpoint auth: login, logout, `me`, ganti password, sesi terbatas.
2. Panel admin: daftar akun, buat akun + password sementara, ubah peran, reset password.
3. CRUD mata kuliah, jadwal, dan tugas dengan filter `workspace_id`.
4. Broadcast pengumuman dan read receipt.
5. Perubahan jadwal append-only + riwayat.
