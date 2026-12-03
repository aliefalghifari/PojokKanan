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

---

## D-011 — RPS 1:1 dengan mata kuliah

**Tanggal:** 2 Desember 2026
**Keputusan:** Satu mata kuliah memiliki tepat satu RPS (`syllabi.course_id unique`). Tidak ada kolom `version` atau `is_current`.
**Alasan:** Satu RPS per mata kuliah per semester sudah cukup untuk kebutuhan pencatatan manual; versioning menambah UI dan aturan migrasi tanpa kebutuhan nyata.
**Konsekuensi:** RPS diganti secara utuh bila berubah. Bila kelak perlu versi, perubahan bersifat aditif (kolom + backfill), bukan migrasi destruktif.
**Alternatif ditolak:** Tabel versi RPS sejak awal (kompleksitas tidak sebanding).

---

## D-012 — Deadline: tanggal wajib, jam opsional

**Tanggal:** 2 Desember 2026
**Keputusan:** `assignments.due_date date not null`, `due_time time null`. Tanpa jam berarti jatuh tempo 23:59 waktu lokal pengguna.
**Alasan:** Banyak tugas hanya punya tanggal; memaksa jam membuat pengguna mengarang nilai.
**Konsekuensi:** Perhitungan "terlewat" wajib memakai zona IANA pengguna, bukan `current_date` server. UTC diturunkan saat dibutuhkan (mis. pengingat).

---

## D-013 — Status tugas: 4 nilai tersimpan, `terlewat` turunan

**Tanggal:** 2 Desember 2026
**Keputusan:** Kolom `status` hanya berisi `belum_mulai`, `dikerjakan`, `siap`, `dikumpulkan`. `terlewat` **tidak disimpan**.
**Alasan:** `terlewat` berubah karena waktu, bukan aksi pengguna; menyimpannya butuh job penyapu dan berisiko basi.
**Konsekuensi:** Filter API `?status=terlewat` diterjemahkan menjadi kondisi query (`status <> 'dikumpulkan' and due_date < hari ini di zona pengguna`). Nilai ini tidak valid sebagai input tulis.

---

## D-014 — Tanpa riwayat status tugas

**Tanggal:** 2 Desember 2026
**Keputusan:** Tidak ada tabel `assignment_status_events`. Hanya `status_changed_at` dan `completed_at`.
**Alasan:** Belum ada kebutuhan produk yang memakai riwayat status; menyimpannya sekarang hanya menambah volume dan kode.
**Konsekuensi:** Analitik progres historis tidak mungkin tanpa menambah tabel baru. Timeline tugas yang ditampilkan nanti diturunkan dari `created_at`/`status_changed_at`/`completed_at`.

---

## D-015 — Pengumpulan tugas hanya timestamp

**Tanggal:** 2 Desember 2026
**Keputusan:** `assignments.completed_at` diisi saat status menjadi `dikumpulkan`, dikosongkan bila status berubah keluar. Tidak ada `submitted_url` atau catatan bukti.
**Alasan:** Bukti pengumpulan sudah diwakili tautan Drive (`drive_resources`); kolom terpisah menduplikasi data dan memicu pertanyaan "mana yang benar".
**Konsekuensi:** Invariant ditegakkan CHECK: `(status = 'dikumpulkan') = (completed_at is not null)`.

---

## D-016 — Perubahan jadwal: satu tanggal, append-only

**Tanggal:** 2 Desember 2026
**Keputusan:** `schedule_changes.effective_date` adalah **satu tanggal** (bukan rentang). Setiap koreksi atau pembatalan adalah record baru; pembatalan menunjuk record asal lewat `reverts_change_id`.
**Alasan:** Satu record = satu pertemuan, sesuai cara pengguna membaca "kuliah tanggal 8 dipindah/dibatalkan". Rentang menimbulkan ambiguitas saat hanya sebagian pertemuan berubah.
**Konsekuensi:** `UPDATE` ditolak trigger; riwayat utuh. Jadwal aktif dihitung dari record terbaru per `(class_schedule_id, effective_date)` yang tidak direvert.

---

## D-017 — Lingkungan database: Supabase Singapore + Postgres lokal

**Tanggal:** 2 Desember 2026
**Keputusan:** Supabase Cloud project Singapore (`ap-southeast-1`, Postgres 17.12) menjadi database bersama untuk dev/staging; Postgres lokal di port 5433 tersedia sebagai alternatif dev offline. Keduanya menerima migrasi `sqlx` yang sama.
**Alasan:** Pooler Singapore memberi latency lebih rendah (±20–30 ms) daripada Tokyo; Postgres lokal menghindari ketergantungan jaringan saat mengembangkan skema.
**Konsekuensi:** Dua lingkungan bisa menyimpang bila migrasi lupa dijalankan. Sebelum ada data nyata, project staging/produksi harus dipisah. Kredensial hanya di `.env` (mode `600`), tidak pernah di dokumen atau log.

---

## D-018 — Crate `store` khusus repository PostgreSQL

**Tanggal:** 2 Desember 2026
**Keputusan:** SQL dan implementasi trait repository ditempatkan di `backend/crates/store`, bukan di `api` atau `core`. `core` hanya memuat trait dan aturan domain; `api` hanya HTTP.
**Alasan:** Aturan proyek melarang SQL di handler dan tipe HTTP di domain. Crate terpisah menjaga batas itu bisa diperiksa oleh compiler, bukan hanya konvensi.
**Konsekuensi:** Workspace Rust bertambah satu anggota. Service di `core` bergantung pada trait (`AuthRepository`), sehingga bisa diuji dengan repository palsu tanpa database. Setiap repository baru ditambahkan ke `store`.

---

## D-019 — Ambang rate limit login dan TTL sesi terbatas

**Tanggal:** 2 Desember 2026
**Keputusan:**
- Per email: 5 kegagalan → lockout 1 menit; lockout berikutnya 5, 15, lalu 60 menit. Penghitung gagal direset setelah login sukses.
- Per IP: 10 kegagalan → lockout 5 menit; berikutnya 15, lalu 60 menit.
- Sesi `scope=password_change` berlaku 15 menit. Sesi penuh mengikuti `SESSION_TTL_HOURS` (default 168 jam).
- Lockout persisten memakai `users.failed_attempts`/`locked_until` dengan tangga yang sama (5/10/15/20 kegagalan).

**Alasan:** Menahan tebak password tanpa mengunci pengguna sah terlalu lama. Ambang per-email dan per-IP diterapkan juga pada email tidak terdaftar agar `429` tidak menjadi alat enumerasi akun.
**Konsekuensi:** Limiter in-memory hilang saat restart dan tidak cocok untuk banyak instance tanpa penyimpanan bersama; lockout persisten di database tetap berlaku. Angka ini bisa ditinjau tanpa perubahan skema.

---

## D-020 — Panel admin: password sementara, pencabutan sesi, proteksi admin terakhir

**Tanggal:** 3 Desember 2026
**Keputusan:**
- Pembuatan akun dan reset password menerbitkan password sementara 20 karakter dari CSPRNG (alfabet tanpa karakter ambigu), disimpan hanya sebagai hash Argon2id, dan dikembalikan plaintext **sekali** di respons. `must_change_password = true`, `temp_password_expires_at = now() + 72 jam`.
- Endpoint `/admin/*` memerlukan sesi penuh dan `role = admin` yang dibaca dari baris `users` pada request tersebut, bukan dari klien.
- Ubah peran, reset password, dan nonaktifkan akun mencabut seluruh sesi pengguna target dalam transaksi yang sama dengan perubahan data dan audit log.
- Pemeriksaan "admin aktif terakhir" memakai `SELECT ... FOR UPDATE` pada baris target. Menurunkan atau menonaktifkan admin aktif terakhir ditolak `422 RULE_VIOLATION`.
- Daftar akun memakai DTO terbatas: id, email, peran, status, timezone, dan timestamp. Hash dan token tidak pernah diserialisasi.

**Alasan:** Mengikuti AGENTS.md #9–#13 dan #25, sekaligus menutup race condition antara dua admin yang saling menurunkan. Mencabut sesi saat peran berubah memastikan hak akses baru tidak tertinggal di sesi lama.

**Konsekuensi:** Admin yang mengubah perannya sendiri ikut kehilangan sesi dan harus login ulang. Operasi enable/disable bersifat idempoten dari sisi status, tetapi tetap menulis audit log setiap dipanggil. Filter audit memakai timestamp RFC 3339; filter tanggal saja belum didukung.
