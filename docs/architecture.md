# Arsitektur

Status: draf v0.2, mengikuti keputusan di `docs/decisions.md`.

## Gambaran

```
Browser
   │  HTTPS, cookie sesi
   ▼
app.domain.com  ── Next.js (App Router, SSR/RSC)
   │  fetch + Cookie header
   ▼
api.domain.com  ── Rust + Axum
   │                 ├── auth (Argon2id, sesi)
   │                 ├── domain (workspace, course, assignment, ...)
   │                 └── admin (users, broadcast, audit)
   ▼
Supabase Cloud  ── PostgreSQL (hanya backend yang terhubung)
```

Tidak ada jalur langsung browser → Supabase. Tidak ada Supabase SDK di frontend.

## Batas komponen

| Komponen | Tanggung jawab | Tidak boleh |
|----------|----------------|-------------|
| `frontend/` | Render UI, routing, state tampilan, pemanggilan API, membaca cookie untuk SSR | Menyimpan secret, akses DB, memakai Supabase SDK |
| `backend/crates/api` | Routing, ekstraksi input, validasi bentuk, CORS, cookie, pemetaan error | Menyimpan logika domain atau SQL |
| `backend/crates/core` | Aturan bisnis, service, trait repository, tipe domain | Bergantung pada tipe HTTP |
| PostgreSQL (Supabase) | Persistensi, constraint, migrasi | Menjadi sumber otorisasi (RLS tidak dipakai) |

## Siklus hidup autentikasi

```
POST /auth/login
  ├─ rate limit (IP + email)
  ├─ lookup user; bila tidak ada → verifikasi dummy hash (waktu setara)
  ├─ verifikasi Argon2id; bila param usang → rehash
  ├─ sukses → buat token 32 byte, simpan SHA-256(token), set cookie
  │            must_change_password? → sesi scope=password_change (15 menit)
  └─ gagal → increment failed_attempts, lockout bertahap, pesan generik

POST /auth/change-password
  ├─ verifikasi password lama, tolak bila sama
  ├─ hash baru, clear flag, revoke semua sesi
  └─ terbitkan sesi penuh baru

Admin reset password
  ├─ generate password sementara baru (tampil sekali)
  ├─ revoke semua sesi user
  └─ audit_logs
```

Setiap request terautentikasi:

1. Baca cookie sesi.
2. Hash token, cari di tabel `sessions` (belum kedaluwarsa, belum dicabut).
3. Muat `users`; tolak bila nonaktif.
4. Bila `must_change_password` dan path bukan ganti-password/me/logout → `403 PASSWORD_CHANGE_REQUIRED`.
5. Bila path `/admin/*`, cek `role = admin` dari database.

## Isolasi data

- Satu user = satu workspace personal, dibuat bersamaan dengan akun.
- Semua entitas akademik membawa `workspace_id`.
- Query repository selalu menerima `workspace_id` sebagai parameter wajib — bukan opsional.
- Test negatif lintas user adalah bagian dari definition of done.

## Cookie, CORS, dan CSRF

| Lingkungan | Cookie | Domain | Atribut |
|---|---|---|---|
| Produksi | `__Secure-session` | `.domain.com` | HttpOnly, Secure, SameSite=Lax, Path=/ |
| Development | `session` | host-only | HttpOnly, SameSite=Lax |

- `__Host-` tidak dipakai karena memerlukan tanpa atribut `Domain`, sedangkan SSR Next.js perlu membaca cookie.
- CORS: origin eksplisit `https://app.domain.com`, `credentials: true`, metode dan header terbatas.
- Semua request non-GET memeriksa `Origin`/`Referer` terhadap allowlist.
- SSR Next.js meneruskan header `Cookie` ke API; tidak menyimpan token di tempat lain.

## Supabase sebagai database

- Koneksi memakai `DATABASE_URL` dengan TLS.
- Pooler transaksi (6543): `statement_cache_capacity=0`. Alternatif session mode (5432) dengan pool ≤ 5 karena batas koneksi Supabase.
- Role `anon`/`authenticated` dicabut aksesnya; RLS deny-all. Backend terhubung sebagai role pemilik skema.
- Tier gratis dapat auto-pause saat idle; catat prosedur aktivasi ulang.
- Migrasi hanya lewat `sqlx migrate`; jangan mencampur dengan Supabase CLI.

## Alur permintaan

1. Klien memanggil endpoint di `docs/api.md`.
2. `api` memvalidasi payload dan sesi.
3. Handler memanggil service di `core`.
4. Service memakai repository untuk baca/tulis dengan `workspace_id`.
5. Respons dipetakan ke DTO dan dikembalikan sebagai JSON.

## Keputusan terbuka

- [ ] Strategi backup/restore dan target RPO/RTO
- [ ] Kebijakan retensi dan ekspor data
- [ ] Apakah admin boleh membaca data akademik pengguna lain
- [ ] Kanal pengingat dan apakah perlu antrean/outbox
- [ ] Strategi observability produksi (log, metrik, alert)
