# Decision Log

Keputusan teknis beserta alasannya. Satu keputusan = satu entri. Jika berubah, tambahkan entri baru yang menunjuk entri lama; jangan hapus jejaknya.

---

## D-001 — Monorepo dengan pemisahan folder

**Tanggal:** 1 Desember 2026
**Keputusan:** Satu repositori berisi `frontend/`, `backend/`, `docs/`, `requirements/`.
**Alasan:** Skala kecil; perubahan kontrak API dan klien sering terjadi bersamaan sehingga satu commit lebih mudah ditinjau.
**Konsekuensi:** Tidak ada versioning terpisah per paket. CI harus menjalankan kedua stack.

---

## D-002 — Next.js + Rust (Axum) + PostgreSQL

**Tanggal:** 1 Desember 2026
**Keputusan:** Next.js App Router untuk UI, Rust + Axum untuk API, PostgreSQL untuk data.
**Alasan:** Next.js memberi SSR dan routing murah; Rust dipilih untuk backend yang ketat tipe dan hemat memori. PostgreSQL cocok untuk relasi mata kuliah–jadwal–tugas.
**Konsekuensi:** Dua toolchain, dua sistem build, dua tahap deploy.

---

## D-003 — Supabase sebagai Postgres terkelola saja

**Tanggal:** 1 Desember 2026
**Keputusan:** Supabase dipakai hanya sebagai database. Tidak memakai Supabase Auth, SDK, anon key, atau PostgREST.
**Alasan:** Autentikasi dan aturan domain sepenuhnya di backend Rust; mengurangi permukaan serangan dan jumlah kredensial yang beredar.
**Konsekuensi:**
- RLS tidak bisa memakai `auth.uid()`; otorisasi ditegakkan di Rust.
- Role `anon`/`authenticated` harus dicabut aksesnya dan RLS di-set deny-all.
- Pooler transaksi memerlukan `statement_cache_capacity=0`.
- Free tier Supabase bisa auto-pause saat idle.

---

## D-004 — Auth kustom di Rust dengan Argon2id

**Tanggal:** 1 Desember 2026
**Keputusan:** Implementasi register/login/sesi sendiri di Axum. Hash password Argon2id (`m=19456`, `t=2`, `p=1`), salt 16 byte per user, string PHC, rehash saat login bila parameter usang.
**Alasan:** Kontrol penuh atas kebijakan hash, sesi, dan audit; menghindari ketergantungan pada layanan auth eksternal.
**Konsekuensi:** Rate limiting, lockout, rotasi sesi, dan reset password menjadi tanggung jawab kita. Wajib ada test keamanan.
**Alternatif ditolak:** Supabase Auth (bcrypt, logika di luar kendali).

---

## D-005 — Password sementara, tanpa SMTP

**Tanggal:** 1 Desember 2026
**Keputusan:** Admin membuat akun dan menerima password sementara sekali tampil. User wajib mengganti saat login pertama. Reset password dilakukan admin.
**Alasan:** Menghindari kebutuhan penyedia email pada MVP; jumlah pengguna kecil sehingga koordinasi manual wajar.
**Konsekuensi:**
- Butuh `must_change_password` + sesi terbatas (`scope=password_change`).
- Password sementara kedaluwarsa 72 jam.
- Kehilangan password berarti menghubungi admin, bukan self-service.
**Risiko:** Password sementara berpindah lewat kanal di luar aplikasi (chat). Mitigasi: masa berlaku pendek, wajib ganti, dan password tidak pernah di-log.

---

## D-006 — Multi-user skala kecil + admin broadcast global

**Tanggal:** 1 Desember 2026
**Keputusan:** MVP mendukung beberapa akun dengan peran `admin` dan `user`. Admin dapat menerbitkan broadcast global (satu arah).
**Alasan:** Kebutuhan nyata pengguna; broadcast global cukup tanpa model kelas.
**Konsekuensi:** PRD berubah dari single-user menjadi multi-user. Skema tetap memakai `workspace_id` agar ruang kelas bisa ditambahkan tanpa migrasi besar.
**Ditolak untuk MVP:** ruang kelas, membership, role per kelas, broadcast per grup.

---

## D-007 — Deployment subdomain terpisah

**Tanggal:** 1 Desember 2026
**Keputusan:** `app.domain.com` (Next.js) dan `api.domain.com` (Rust).
**Alasan:** Pemisahan deployment dan skala jelas; masih satu registrable domain sehingga `SameSite=Lax` tetap bekerja.
**Konsekuensi:**
- Cookie memakai `__Secure-session` + `Domain=.domain.com` (bukan `__Host-`) agar SSR Next.js bisa membacanya.
- Cookie berlaku untuk seluruh subdomain: jangan host aplikasi pihak ketiga di domain yang sama.
- CORS wajib `credentials: true` dengan origin eksplisit.

---

## D-008 — `workspace_id` sejak awal

**Tanggal:** 1 Desember 2026
**Keputusan:** Semua data akademik dimiliki workspace, bukan langsung user. Satu user = satu workspace personal yang dibuat saat akun dibuat.
**Alasan:** Migrasi ke ruang kelas bersama nanti tidak perlu menulis ulang skema atau memindahkan kepemilikan.
**Konsekuensi:** Setiap query menambah filter `workspace_id`; lupa memfilter = kebocoran data. Test negatif lintas user wajib.

---

## D-009 — Perubahan jadwal append-only

**Tanggal:** 1 Desember 2026
**Keputusan:** `ScheduleChange` tidak pernah menimpa `ClassSchedule`. Pembatalan membuat record baru.
**Alasan:** Pengguna harus bisa melihat jadwal lama, jadwal berlaku, dan alasan perubahan; kesalahan input bisa dikoreksi tanpa kehilangan riwayat.
**Konsekuensi:** Butuh logika penentuan jadwal berlaku (prioritas + tanggal efektif) di `core`.

---

## D-010 — Drive hanya tautan di MVP

**Tanggal:** 1 Desember 2026
**Keputusan:** Simpan URL/ID folder atau file yang ditempel pengguna. Tidak ada OAuth, tidak ada pembacaan isi folder.
**Alasan:** Integrasi Drive menambah beban consent, review scope, dan penanganan kegagalan yang tidak sebanding dengan nilai MVP.
**Konsekuensi:** Tautan bisa mati atau kehilangan izin; aplikasi hanya menampilkan tautan, bukan menjamin akses.
