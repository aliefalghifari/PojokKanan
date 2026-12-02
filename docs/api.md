# Kontrak API

Status: draf v0.2. Auth inti (`/auth/*`) sudah diimplementasikan; endpoint lain masih rencana.

## Konvensi

- Base path: `/api/v1`
- Format: JSON (`Content-Type: application/json`)
- Autentikasi: cookie sesi (`__Secure-session` di produksi, `session` di dev). Tidak ada token di header.
- Semua request non-GET wajib menyertakan `Origin` yang diizinkan.
- Error konsisten:

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "Pesan yang bisa dibaca manusia",
    "details": {}
  }
}
```

| Status | Kode umum | Kapan dipakai |
|--------|-----------|---------------|
| 200 | — | Sukses |
| 201 | — | Resource dibuat |
| 204 | — | Sukses tanpa isi |
| 400 | `VALIDATION_FAILED` | Input tidak valid |
| 401 | `UNAUTHENTICATED` | Tidak ada sesi / sesi kedaluwarsa |
| 403 | `FORBIDDEN` | Bukan pemilik data atau bukan admin |
| 403 | `PASSWORD_CHANGE_REQUIRED` | Sesi terbatas, wajib ganti password |
| 404 | `NOT_FOUND` | Resource tidak ada atau bukan milik pengguna |
| 409 | `CONFLICT` | Duplikat (mis. email sudah dipakai) |
| 422 | `RULE_VIOLATION` | Melanggar aturan domain (mis. admin terakhir) |
| 429 | `RATE_LIMITED` | Terlalu banyak percobaan |
| 500 | `INTERNAL` | Kesalahan server |
| 503 | `SERVICE_UNAVAILABLE` | Dependensi (database) tidak tersedia |

Catatan: resource milik pengguna lain dikembalikan `404`, bukan `403`, untuk menghindari kebocoran keberadaan data.

## Auth

| Method | Path | Deskripsi | Auth |
|--------|------|-----------|------|
| POST | `/auth/login` | Login email + password, set cookie sesi | — |
| POST | `/auth/logout` | Cabut sesi saat ini, hapus cookie | Sesi |
| POST | `/auth/logout-all` | Cabut semua sesi pengguna | Sesi |
| GET | `/auth/me` | Profil ringkas + status `must_change_password` | Sesi |
| POST | `/auth/change-password` | Ganti password, cabut sesi lain, terbitkan sesi penuh | Sesi |

```json
// POST /auth/login
{ "email": "user@example.com", "password": "..." }

// 200 — body tidak pernah memuat token; token hanya di Set-Cookie
{
  "user": {
    "id": "uuid",
    "email": "user@example.com",
    "role": "user",
    "must_change_password": false,
    "timezone": "Asia/Jakarta"
  }
}
```

```json
// POST /auth/change-password
{ "current_password": "...", "new_password": "..." }

// 200 — bentuk sama dengan login, cookie sesi diganti
```

`POST /auth/logout` dan `POST /auth/logout-all` mengembalikan `204` dengan `Set-Cookie` yang mengosongkan sesi.

Aturan:

- Pesan gagal login selalu `401 UNAUTHENTICATED` dengan `"Email atau password salah"`, termasuk email tidak dikenal, password salah, akun nonaktif, dan password sementara kedaluwarsa.
- Setelah ambang percobaan, email **dan** IP dikunci sementara. Responsnya `429 RATE_LIMITED`; email tidak dikenal mengalami ambang yang sama agar tidak bisa dipakai untuk enumerasi akun. Nilai ambang ada di `docs/decisions.md` (D-019).
- Bila `must_change_password = true`, sesi yang diterbitkan ber-scope `password_change` dan hanya boleh mengakses `me`, `logout`, `logout-all`, dan `change-password`. Endpoint lain menjawab `403 PASSWORD_CHANGE_REQUIRED`.
- `change-password` memverifikasi password lama, menolak password baru yang sama (`422 RULE_VIOLATION`), mencabut **semua** sesi pengguna, lalu menerbitkan sesi penuh baru.
- Respons auth tidak pernah memuat `password_hash`, token mentah, atau hash token.

## Admin

Seluruh endpoint di bawah memerlukan `role = admin` yang diverifikasi dari database, dan menulis `audit_logs`.

| Method | Path | Deskripsi |
|--------|------|-----------|
| GET | `/admin/users` | Daftar akun (tanpa hash/token) |
| POST | `/admin/users` | Buat akun; respons memuat password sementara **sekali** |
| PATCH | `/admin/users/{id}/role` | Ubah peran `admin`/`user` |
| POST | `/admin/users/{id}/reset-password` | Terbitkan password sementara baru, cabut sesi |
| POST | `/admin/users/{id}/disable` | Nonaktifkan akun, cabut sesi |
| POST | `/admin/users/{id}/enable` | Aktifkan kembali akun |
| GET | `/admin/announcements` | Daftar pengumuman (termasuk nonaktif) |
| POST | `/admin/announcements` | Terbitkan broadcast global |
| PATCH | `/admin/announcements/{id}` | Ubah atau nonaktifkan pengumuman |
| GET | `/admin/audit-logs` | Daftar audit dengan filter aktor/aksi/tanggal |

```json
// POST /admin/users
{ "email": "user@example.com", "role": "user" }

// 201
{
  "user": { "id": "uuid", "email": "user@example.com", "role": "user" },
  "temporary_password": "XXXX-XXXX-XXXX-XXXX",
  "expires_at": "2026-12-04T15:00:00Z"
}
```

Aturan: `temporary_password` tidak pernah dikembalikan lagi. Menurunkan/menonaktifkan admin terakhir → `422 RULE_VIOLATION`.

## Pengumuman (pengguna)

| Method | Path | Deskripsi |
|--------|------|-----------|
| GET | `/announcements` | Pengumuman aktif untuk pengguna |
| POST | `/announcements/{id}/read` | Tandai sudah dibaca (idempoten) |

## Data akademik

Semua endpoint memerlukan sesi penuh (bukan `password_change`). Semua resource dibatasi ke `workspace_id` pengguna.

| Method | Path | Deskripsi |
|--------|------|-----------|
| GET/POST | `/courses` | Daftar / buat mata kuliah |
| GET/PATCH/DELETE | `/courses/{id}` | Detail / ubah / arsipkan |
| GET/POST | `/courses/{id}/schedules` | Jadwal reguler |
| PATCH/DELETE | `/schedules/{id}` | Ubah / hapus jadwal |
| GET/POST | `/courses/{id}/schedule-changes` | Perubahan jadwal |
| POST | `/schedule-changes/{id}/cancel` | Batalkan perubahan (record baru) |
| GET | `/courses/{id}/schedule-changes/history` | Riwayat perubahan |
| GET/POST | `/assignments` | Daftar (dengan filter) / buat tugas |
| GET/PATCH/DELETE | `/assignments/{id}` | Detail / ubah / hapus |
| GET/POST | `/courses/{id}/syllabus` | RPS mata kuliah (1:1) |
| GET/POST | `/syllabus/{id}/outcomes` | CPMK |
| GET/POST | `/syllabus/{id}/topics` | Bab/topik |
| GET | `/dashboard` | Ringkasan tugas, jadwal, perubahan, pengumuman |

Filter `GET /assignments`:

```
?course_id=uuid&status=belum_mulai|dikerjakan|siap|dikumpulkan|terlewat
&deadline_from=2026-12-01&deadline_to=2026-12-31&page=1&per_page=20
```

Catatan: `terlewat` adalah nilai **turunan** (status belum `dikumpulkan` dan `due_date` sudah lewat menurut zona waktu pengguna). Nilai ini hanya valid sebagai filter baca, bukan sebagai input saat membuat/mengubah tugas. Empat status tersimpan: `belum_mulai`, `dikerjakan`, `siap`, `dikumpulkan`.

## Health

| Method | Path | Deskripsi | Auth |
|--------|------|-----------|------|
| GET | `/health` | Status proses | — |
| GET | `/health/db` | Cek koneksi database | — |

<!-- Tambahkan endpoint lain di atas baris ini, beserta contoh request/response. -->
