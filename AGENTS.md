# Academic Hub — Project Instructions

Aturan operasional untuk agent. Ruang lingkup produk ada di `docs/prd.md`; dokumen ini mengikat cara kerja, bukan menduplikasi requirement.

## Konteks

Aplikasi manajemen akademik personal untuk **beberapa pengguna terdaftar** (skala kecil, bukan publik). Setiap user punya workspace pribadi; data akademik **tidak** dibagi antar user di MVP. Admin dapat mengirim broadcast global ke semua user.

Sumber kebenaran:
- `docs/prd.md` — ruang lingkup produk dan prioritas
- `docs/architecture.md` — batas komponen dan alur data
- `docs/api.md` — kontrak HTTP
- `docs/decisions.md` — keputusan teknis beserta alasannya

## Stack terkunci

| Lapisan | Pilihan |
|---------|---------|
| Frontend | Next.js (App Router) + TypeScript strict + Tailwind |
| Backend | Rust + Axum + sqlx |
| Database | PostgreSQL via Supabase Cloud |
| Auth | Kustom di Rust (Argon2id), bukan Supabase Auth |
| Migrasi | `sqlx migrate` — satu-satunya sumber skema |

Jangan menambah framework, ORM, atau layanan auth lain tanpa persetujuan.

## Keamanan — non-negotiable

1. Password **tidak pernah** ditangani di frontend dan tidak pernah masuk log, pesan error, atau respons API.
2. Hash password: **Argon2id** (`argon2` crate), string PHC, parameter `m=19456 KiB, t=2, p=1`, salt acak 16 byte per user. Rehash saat login bila parameter di DB lebih lemah. Dilarang SHA/MD5/enkripsi reversibel untuk password.
3. Token sesi: 32 byte dari CSPRNG. Database **hanya** menyimpan SHA-256 dari token. Perbandingan hash memakai perbandingan konstan-waktu.
4. Cookie sesi: `HttpOnly; Secure; SameSite=Lax; Path=/`.
   - Produksi: `__Secure-session` dengan `Domain=.domain.com` (bukan `__Host-`, karena frontend perlu membacanya saat SSR).
   - Development: `session` host-only, tanpa `Secure`.
5. Semua request non-GET wajib lolos pemeriksaan `Origin`/`Referer` terhadap allowlist. CORS hanya origin eksplisit + `credentials: true`; wildcard dilarang.
6. Login: rate limit per IP dan per email, lockout bertahap, verifikasi terhadap **dummy hash** saat email tidak dikenal agar waktu respons mirip. Semua pesan gagal login generik (cegah enumerasi akun).
7. Ganti password atau ubah role → cabut seluruh sesi lain pengguna tersebut.
8. Otorisasi selalu di server. `role` dibaca dari tabel `users`, bukan dari input klien atau klaim yang bisa dipalsukan.

## Akun & password sementara

9. Akun dibuat oleh admin (tidak ada signup publik). Server membuat password sementara 20 karakter dari CSPRNG, menyimpannya sebagai hash, dan mengembalikan plaintext **sekali** di respons pembuatan. Plaintext tidak boleh disimpan, di-log, atau dikirim ulang.
10. Password sementara: `must_change_password = true`, `temp_password_expires_at = now + 72 jam`.
11. Selama `must_change_password`, sesi dibatasi `scope=password_change` dan hanya boleh mengakses ganti password, `me`, dan logout. Endpoint lain → `403 PASSWORD_CHANGE_REQUIRED`.
12. Reset password hanya lewat admin (tanpa SMTP di MVP): password sementara baru, cabut semua sesi, tulis audit log.
13. Admin terakhir tidak boleh diturunkan atau dinonaktifkan. Tolak aksi tersebut di server.

## Supabase = Postgres saja

14. Frontend **tidak** memakai Supabase SDK, anon key, atau PostgREST. Hanya backend yang terhubung ke database.
15. Cabut akses role `anon`/`authenticated`, aktifkan RLS deny-all. RLS bukan mekanisme otorisasi di sini — isolasi data ditegakkan di Rust.
16. Pooler transaksi (port `6543`) tidak mendukung prepared statement lintas transaksi: set `statement_cache_capacity=0`, atau pakai session mode (`5432`) dengan pool ≤ 5.
17. Jangan menjalankan perintah destruktif (`DROP`, reset, truncate massal) terhadap database Supabase tanpa izin eksplisit.

## Isolasi data

18. Setiap baris data akademik membawa `workspace_id`. Setiap query wajib memfilter `workspace_id` **dan** kepemilikan.
19. Test negatif wajib ada untuk setiap endpoint baru: user A tidak boleh membaca/mengubah data user B.
20. Admin **tidak** otomatis boleh membaca data akademik user lain. Broadcast dan manajemen akun adalah wewenang admin; isi mata kuliah/tugas user bukan.

## Aturan domain

21. `ScheduleChange` bersifat append-only. Jangan menimpa `ClassSchedule`. Pembatalan = record baru; riwayat tetap tersimpan.
22. Google Drive: simpan URL/ID dan metadata minimum saja. Jangan menyalin, memindahkan, atau menghapus berkas user. Tautan bukan bukti akses.
23. Waktu disimpan sebagai UTC (`timestamptz`). Tampilan memakai zona IANA pengguna. Jadwal mingguan menyimpan zona IANA eksplisit.
24. Broadcast: satu baris `announcements` untuk semua user + `announcement_reads` per user. Jangan membuat fan-out per user. Operasi harus idempoten.
25. Semua aksi admin (buat user, ubah role, reset password, nonaktifkan, terbitkan broadcast) menulis `audit_logs`.

## Pagar scope

Jangan membangun tanpa instruksi eksplisit:

- ruang kelas bersama, membership, atau role per kelas
- OAuth/Google Drive API, sinkronisasi berkas
- email, push, WhatsApp, atau sinkronisasi kalender
- impor RPS otomatis dari PDF/Word
- analitik lanjutan, kolaborasi real-time
- signup publik atau multi-tenant di luar workspace personal

Jika sebuah task mengarah ke sana, berhenti dan tanyakan.

## Konvensi kode

**Rust**
- `crates/api` hanya menangani HTTP: routing, ekstraksi, validasi bentuk, pemetaan error.
- `crates/core` memuat domain, service, dan trait repository. Tidak boleh bergantung pada tipe HTTP.
- Handler tipis dan tanpa SQL. Query hanya di implementasi repository.
- Error domain dipetakan ke status HTTP di lapisan `api`, dengan envelope dari `docs/api.md`.

**TypeScript**
- Server Component sebagai default. `"use client"` hanya bila butuh interaktivitas.
- Frontend tidak pernah mengakses database secara langsung.
- Tipe request/response mengikuti `docs/api.md`.

## Environment

Backend:
```
DATABASE_URL
BIND_ADDR
SESSION_COOKIE_NAME
SESSION_COOKIE_DOMAIN
SESSION_TTL_HOURS
CORS_ALLOWED_ORIGIN
RUST_LOG
```

Frontend:
```
NEXT_PUBLIC_API_URL
```

Jangan commit `.env`. Perbarui `.env.example` setiap menambah variabel baru.

## Definition of done

- `cargo fmt --check && cargo clippy -- -D warnings && cargo test`
- `npm run lint && npm run build`
- Perubahan API → `docs/api.md` diperbarui
- Perubahan skema → migrasi `sqlx` baru + `docs/architecture.md` diperbarui
- Endpoint baru → ada test otorisasi lintas user
- Diff tidak mengandung secret, password, atau token

## Keputusan yang belum boleh diasumsikan

- Apakah deadline wajib menyertakan jam, atau tanggal saja
- Set daftar status tugas final
- Kanal pengingat (in-app saja atau eksternal)
- Format RPS untuk impor
- Kebijakan retensi dan ekspor data

Tanyakan, jangan pilih sendiri.
