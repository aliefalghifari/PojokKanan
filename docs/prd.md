# PRD & System Requirements — Academic Hub

**Nama kerja:** Academic Hub
**Status:** Draft untuk validasi
**Tanggal:** 1 Desember 2026
**Versi:** 0.2

> **Revisi 0.2** (hasil sesi perencanaan): MVP mencakup beberapa akun skala kecil dengan peran admin/user, broadcast pengumuman global oleh admin, autentikasi kustom di backend Rust (Argon2id), dan Supabase dipakai sebagai PostgreSQL terkelola saja. Aturan operasional ada di `AGENTS.md`; keputusan teknis di `docs/decisions.md`.
>
> Butir berlabel **Asumsi** atau **Pertanyaan terbuka** belum dikonfirmasi. MVP berfokus pada ruang kerja personal per pengguna; kesiapan shared berarti model data tidak menghalangi satu kelas menjadi ruang kerja bersama kelak, bukan fitur kolaborasi kelas di MVP.

## 1. Ringkasan produk

Academic Hub adalah website untuk memusatkan pengelolaan aktivitas akademik personal: mata kuliah, jadwal, perubahan jadwal, tugas dan deadline, folder tugas Google Drive, serta RPS dan struktur bab/CPMK. Dashboard memberi ringkasan yang membantu pengguna mengetahui apa yang harus dikerjakan dan perubahan apa yang perlu diperhatikan.

Aplikasi dipakai oleh sejumlah kecil pengguna terdaftar (bukan publik). Setiap pengguna mengelola ruang kerja pribadinya sendiri; admin dapat menerbitkan pengumuman (broadcast) ke seluruh pengguna.

## 2. Problem statement

Informasi kuliah dan tugas berpotensi tersebar antara folder Drive, jadwal, dokumen RPS, serta pesan perubahan jadwal. Akibatnya, pengguna perlu berpindah-pindah sumber untuk mengetahui tugas, deadline, materi, lokasi file, dan jadwal terbaru. Produk perlu mengurangi beban pencatatan ganda dan risiko melewatkan perubahan atau deadline.

**Asumsi:** pengguna utama adalah mahasiswa yang mengelola satu atau lebih mata kuliah sendiri. Aplikasi dipakai beberapa akun sejak pilot, dengan skala puluhan pengguna, bukan ribuan. Tingkat otomatisasi Drive, cara menerima broadcast, dan format sumber RPS belum diketahui.

## 3. Goals dan non-goals

### Goals
- Memberi tampilan terpusat untuk mata kuliah, jadwal, tugas, deadline, dan progres materi.
- Menghubungkan item tugas dengan file/folder Drive yang sudah dimiliki pengguna.
- Mencatat perubahan jadwal dengan jelas, termasuk jadwal lama dan baru.
- Mendukung pencatatan RPS, bab, serta CPMK secara terstruktur.
- Menyediakan akun dengan peran admin dan user, di mana admin dapat mengelola akun dan menerbitkan broadcast.
- Menyediakan fondasi domain yang dapat diperluas menjadi ruang bersama untuk satu kelas.

### Non-goals MVP
- LMS penuh: ujian, nilai, presensi, forum, materi ajar hosting, atau pengumpulan resmi ke kampus.
- Kolaborasi atau berbagi data akademik antar pengguna (ruang kelas bersama). Broadcast admin satu arah bukan bentuk berbagi data akademik.
- Mengirim pesan otomatis ke grup kelas eksternal atau mengelola daftar mahasiswa per kelas.
- Mengubah atau memindahkan file pengguna di Drive.
- Sinkronisasi dua arah penuh dengan kalender, LMS, atau sistem akademik kampus.
- Signup publik tanpa persetujuan admin.

## 4. Persona

**Mahasiswa pengelola akademik personal** — mengelola beberapa mata kuliah, memiliki folder Drive untuk tugas, perlu mengetahui deadline dan perubahan jadwal, serta ingin memetakan materi kuliah terhadap RPS/CPMK. Butuh ringkasan sederhana dan cara cepat membuka sumber asli.

**Admin (dosen/koordinator kecil)** — membuat akun pengguna, mereset password, dan menerbitkan pengumuman yang tampil ke semua pengguna. Tidak mengelola data akademik pribadi pengguna lain.

**Persona future:** koordinator yang membuat pengumuman untuk anggota satu kelas tertentu; mahasiswa anggota yang mengikuti ruang kelas. Belum menjadi target MVP.

## 5. Use cases dan user stories

- Sebagai mahasiswa, saya ingin membuat mata kuliah beserta jadwal reguler supaya tugas dan jadwal terkait dapat dikelompokkan.
- Saya ingin mencatat tugas dengan deadline, status, dan tautan Drive agar tahu apa yang perlu dikerjakan dan di mana filenya.
- Saya ingin menghubungkan folder Drive yang sudah ada tanpa menyalin atau memindahkan berkas.
- Saya ingin mencatat perubahan jadwal dengan waktu lama, waktu baru, alasan, dan status agar versi terbaru mudah dikenali.
- Saya ingin melihat tugas terdekat dan jadwal berikutnya di dashboard.
- Saya ingin mencatat RPS, bab, dan CPMK lalu memantau status materi.
- Saya ingin menandai tugas selesai dikumpulkan dan menyimpan tautan bukti/file.
- Sebagai admin, saya ingin membuat akun dengan password sementara agar pengguna bisa mulai tanpa proses signup publik.
- Sebagai admin, saya ingin mereset password pengguna agar akses bisa dipulihkan tanpa email.
- Sebagai pengguna, saya ingin melihat pengumuman dari admin di dashboard dan menandainya sudah dibaca.

## 6. Ruang lingkup dan fase

### MVP — multi-pengguna skala kecil
- Akun dan autentikasi kustom: email + password (Argon2id), sesi cookie, peran `admin`/`user`.
- Pembuatan akun oleh admin dengan password sementara; pengguna wajib mengganti password saat login pertama. Tanpa SMTP di MVP.
- Manajemen pengguna oleh admin: daftar akun, ubah peran, reset password, nonaktifkan akun, audit log.
- Broadcast pengumuman global oleh admin, tampil di dashboard, dengan status baca per pengguna.
- Ruang kerja personal per akun (satu workspace per pengguna).
- CRUD mata kuliah dan jadwal reguler.
- Tugas/deadline/status serta tautan file/folder Drive.
- Hubungkan folder Drive yang sudah ada; baseline berupa URL/ID folder yang dicatat pengguna. Integrasi API dan pemilihan folder menjadi opsi setelah kebutuhan OAuth dikonfirmasi.
- Catatan perubahan jadwal dengan riwayat dan tampilan jadwal berlaku.
- RPS/CPMK/bab dicatat manual, progres materi sederhana.
- Dashboard tugas dan jadwal mendatang.
- Pengingat dalam aplikasi sebagai opsi MVP bila kanal dan waktu pengingat disepakati; tidak mengasumsikan broadcast eksternal.

### Fase berikutnya
1. Integrasi Google Drive API (OAuth, pemilih folder, daftar file, status akses, pembaruan metadata) jika nilai dan kebutuhan akses terkonfirmasi.
2. Notifikasi push/email/kalender dan aturan pengingat yang dapat dikonfigurasi.
3. Impor RPS dari PDF/dokumen dengan ekstraksi yang harus ditinjau pengguna.
4. Shared class workspace: undangan/keanggotaan, peran per kelas, broadcast per kelas, audit, dan moderasi.
5. Sinkronisasi kalender dan analitik progres lanjutan.

## 7. Functional requirements

Prioritas: **MVP** atau **Future**. Acceptance criteria adalah hasil yang dapat diamati.

| ID | Requirement | Prioritas | Acceptance criteria |
|---|---|---|---|
| FR-001 | Pengguna mengelola mata kuliah: nama, kode opsional, semester opsional, warna opsional, status aktif/arsip. | MVP | Mata kuliah dapat dibuat, dibaca, diperbarui, diarsipkan; tugas dan jadwal terkait tetap terhubung setelah arsip. |
| FR-002 | Pengguna mencatat jadwal reguler per mata kuliah: hari, waktu mulai/selesai, lokasi/tautan opsional, zona waktu. | MVP | Jadwal tampil pada hari/waktu lokal; waktu selesai harus sesudah mulai; dapat diedit/dihapus. |
| FR-003 | Pengguna mencatat tugas: judul, mata kuliah, deskripsi, deadline, status, prioritas opsional, tautan Drive opsional. | MVP | Tugas tersimpan dan tampil dalam daftar; validasi mata kuliah wajib dan deadline opsional/required sesuai keputusan produk (lihat pertanyaan terbuka). |
| FR-004 | Pengguna mengubah status tugas (Belum mulai, Dikerjakan, Siap dikumpulkan, Dikumpulkan, Terlewat, atau status yang disederhanakan). | MVP | Status terlihat pada daftar dan dashboard; perubahan status disimpan dengan waktu perubahan. |
| FR-005 | Pengguna mengaitkan folder/file Drive melalui tautan atau integrasi terotorisasi. | MVP (tautan); Future (API) | Tautan dapat dibuka; tautan tidak dianggap bukti akses valid. Bila API dipakai, status izin/akses yang gagal terlihat dan tidak mengubah file. |
| FR-006 | Pengguna membuat perubahan jadwal dengan jadwal lama, jadwal pengganti, tanggal berlaku, alasan, dan status. | MVP | Perubahan aktif ditandai; jadwal lama tetap menjadi riwayat; pembatalan mengembalikan jadwal reguler atau perubahan sebelumnya. |
| FR-007 | Pengguna melihat riwayat perubahan jadwal. | MVP | Riwayat diurutkan berdasarkan waktu pembuatan/efektif dan menampilkan nilai sebelum/sesudah. |
| FR-008 | Pengguna membuat struktur RPS: dokumen/tautan, CPMK, bab/topik, urutan, target atau minggu, dan status progres. | MVP (manual) | Item dapat ditambah/edit/urutkan; progres dapat diubah; hubungan mata kuliah terjaga. |
| FR-009 | Dashboard menampilkan tugas jatuh tempo, tugas terlambat, jadwal berikutnya, perubahan jadwal terbaru, dan pengumuman aktif. | MVP | Widget hanya memuat data pengguna; keadaan kosong dan loading/error memiliki pesan yang dapat dipahami. |
| FR-010 | Pengguna mencari/memfilter tugas berdasarkan mata kuliah, status, dan rentang deadline. | MVP | Filter dapat dikombinasikan dan hasil sesuai kriteria. |
| FR-011 | Sistem memberi pengingat tugas/perubahan jadwal melalui kanal yang dipilih. | Future / keputusan MVP | Pengingat mengikuti preferensi dan zona waktu; kegagalan pengiriman tercatat; duplikasi dicegah. |
| FR-012 | Pengguna mengimpor struktur RPS dari berkas. | Future | Hasil ekstraksi ditampilkan untuk konfirmasi/edit sebelum menjadi data aktif. |
| FR-013 | Pengguna bergabung/membuat ruang kelas dan berbagi jadwal/tugas/pengumuman berdasarkan peran. | Future | Anggota hanya melihat data ruang yang diikuti; aksi dibatasi menurut peran dan tercatat. |
| FR-014 | Autentikasi akun: login email + password, sesi cookie, logout, logout semua perangkat, ganti password. | MVP | Password disimpan sebagai hash Argon2id; login gagal dibatasi rate limit; ganti password mencabut sesi lain; tidak ada pesan yang membocorkan keberadaan akun. |
| FR-015 | Admin mengelola akun: membuat akun dengan password sementara, melihat daftar, mengubah peran, mereset password, menonaktifkan akun. | MVP | Password sementara tampil sekali dan wajib diganti saat login pertama; admin terakhir tidak bisa diturunkan/dinonaktifkan; setiap aksi tercatat di audit log. |
| FR-016 | Admin menerbitkan broadcast pengumuman global. | MVP | Pengumuman tampil untuk semua pengguna aktif; pengguna dapat menandai sudah dibaca; hanya admin yang dapat membuat/menghapus; aksi tercatat. |
| FR-017 | Sistem mencatat audit log untuk aksi admin dan perubahan status penting. | MVP | Log memuat aktor, aksi, target, timestamp, dan tidak memuat password/token. |

## 8. Non-functional requirements

- **Autentikasi:** password di-hash Argon2id (`m=19456 KiB, t=2, p=1`) dengan salt per pengguna; rehash otomatis saat login bila parameter usang. Password tidak pernah masuk log, error, atau respons.
- **Sesi:** token 32 byte dari CSPRNG, hanya hash SHA-256 yang disimpan; cookie `HttpOnly; Secure; SameSite=Lax`; rotasi saat login dan perubahan hak akses; pencabutan massal saat ganti password.
- **Anti-abuse:** rate limit login per IP dan per email, lockout bertahap, verifikasi dummy pada email tidak dikenal untuk menyamakan waktu respons.
- **Keamanan & privasi:** otorisasi ditegakkan di server untuk setiap data; cek `Origin`/`Referer` untuk request non-GET; CORS hanya origin eksplisit.
- **Isolasi data:** seluruh kueri MVP dibatasi ke workspace pemilik; pengujian lintas pengguna diperlukan sebelum rilis.
- **Ketersediaan & pemulihan:** backup terjadwal dan prosedur restore ditetapkan sebelum produksi; target RPO/RTO masih terbuka. Catat risiko auto-pause pada tier gratis Supabase.
- **Kinerja:** dashboard umum memuat cepat pada koneksi normal; target angka dan batas data perlu ditetapkan lewat uji awal.
- **Aksesibilitas:** navigasi keyboard, label yang jelas, kontras memadai, dan tampilan responsif ponsel/desktop.
- **Waktu:** tanggal disimpan sebagai waktu standar dengan zona waktu pengguna/kelas eksplisit; daylight saving ditangani bila berlaku.
- **Keandalan integrasi:** kegagalan Google API tidak menghilangkan catatan lokal; retry terbatas dan status koneksi terlihat.
- **Auditabilitas:** perubahan jadwal, status tugas, dan seluruh aksi admin memiliki timestamp dan aktor.
- **Portabilitas:** ekspor data pengguna dan penghapusan akun/data perlu dipertimbangkan sebelum rilis publik.

## 9. Domain model / entitas

- **User** — identitas akun: email unik, `password_hash` (PHC Argon2id), `role` (`admin`/`user`), status aktif, zona waktu, flag `must_change_password`, `temp_password_expires_at`, penghitung gagal login.
- **Session** — sesi aktif: hash token, user, `scope`, user agent, IP, waktu terakhir dipakai, kedaluwarsa, waktu pencabutan.
- **AuditLog** — aktor, aksi, target, metadata, timestamp.
- **Workspace** — ruang personal dengan pemilik; kelak bertipe personal/class. Data domain dimiliki workspace agar migrasi ke ruang kelas tidak mengandalkan kepemilikan langsung user.
- **WorkspaceMembership** — user, workspace, peran, status undangan; future untuk kelas.
- **Course** — mata kuliah dalam workspace.
- **ClassSchedule** — jadwal reguler milik Course; hari/waktu/lokasi/zona waktu.
- **ScheduleChange** — perubahan bertanggal/berlaku, nilai lama dan baru, alasan, status; terkait Course dan opsional jadwal.
- **Assignment** — tugas terkait Course, deadline, status, prioritas, deskripsi.
- **DriveResource** — provider, file/folder ID atau URL, nama opsional, jenis, pemilik/ruang, status akses terakhir; jangan menyimpan isi berkas di MVP.
- **Syllabus** — RPS/tautan/dokumen terkait Course; satu RPS per mata kuliah (tanpa versi).
- **LearningOutcome (CPMK)** — kode/teks/urutan pada Syllabus.
- **Topic/Chapter** — bab/topik, urutan, target minggu, status progres; dapat dipetakan ke satu atau lebih CPMK melalui relasi many-to-many.
- **Announcement** — broadcast admin: penulis, judul, isi, tingkat kepentingan, audiens (`all` pada MVP), waktu terbit, waktu kedaluwarsa.
- **AnnouncementRead** — status baca per pengguna terhadap satu pengumuman.
- **Reminder** — objek jadwal pengingat dan status delivery bila fitur diaktifkan (future).

Relasi utama: User 1—1 Workspace (personal, MVP); Workspace 1—N Course; Course 1—N ClassSchedule, ScheduleChange, Assignment, Syllabus; Syllabus 1—N CPMK dan Topic; Topic N—N CPMK; Assignment 0—N DriveResource; Assignment/Course dapat memiliki reminder; User N—N Workspace melalui WorkspaceMembership pada fase shared; Admin 1—N Announcement; Announcement N—N User melalui AnnouncementRead. Identitas pemilik/workspace harus tersedia sejak MVP.

## 10. Integrasi Google Drive

### MVP dasar
- Terima URL folder/file yang diberikan pengguna, validasi format secara ringan, simpan referensi dan tampilkan tautan buka di Drive.
- Jangan menganggap tautan berarti aplikasi mendapat izin membaca isi folder.
- Hindari menyimpan salinan file atau mengubah struktur folder.

### Integrasi API (fase lanjutan / keputusan)
- OAuth Google dengan scope paling sempit yang cukup; jelaskan izin sebelum otorisasi.
- Pengguna memilih folder tertentu; simpan ID dan metadata minimum, bukan konten file.
- Tampilkan status koneksi, izin dicabut, item dihapus/tidak ditemukan, dan waktu sinkronisasi terakhir.
- Tentukan apakah daftar file dibaca on-demand atau disinkronkan berkala; hormati batas/rate limit dan kebijakan retensi.
- Sediakan disconnect/revoke dan hapus token sesuai kebijakan.

## 11. Notifications dan alur perubahan jadwal

**Alur MVP (perubahan jadwal):** pengguna membuka Course → mencatat perubahan (jadwal lama, jadwal baru, tanggal berlaku, alasan) → meninjau dan menyimpan → sistem menandai perubahan sebagai aktif → dashboard menampilkan perubahan dan jadwal yang berlaku → pengguna dapat mengoreksi atau membatalkan; riwayat tetap tersimpan.

**Broadcast MVP (global):** admin membuka panel admin → menulis pengumuman (judul, isi, tingkat kepentingan, masa berlaku) → sistem memverifikasi peran admin → menyimpan satu baris `Announcement` dengan audiens `all` → pengumuman tampil di dashboard seluruh pengguna aktif → pengguna menandai sudah dibaca (satu baris `AnnouncementRead` per pengguna) → admin dapat menonaktifkan pengumuman tanpa menghapus riwayat audit. Tidak ada fan-out per pengguna dan tidak ada pengiriman eksternal.

**Broadcast shared future:** anggota yang berwenang membuat pengumuman → sistem memvalidasi ruang dan peran → menyimpan pengumuman beserta snapshot waktu lama/baru → membuat delivery per anggota → mengirim melalui kanal yang disetujui → mencatat status terkirim/gagal → menyediakan tautan menuju detail. Definisikan idempotensi agar retry tidak menggandakan broadcast. Pengumuman terkoreksi harus menjadi pembaruan yang tertaut, bukan menghapus jejak yang telah dibaca.

**Pengingat tugas:** deadline disimpan pada zona waktu yang jelas; pengguna memilih kanal dan jarak pengingat; kirim berdasarkan preferensi; jangan kirim bila tugas diarsipkan/dikumpulkan sesuai aturan yang ditetapkan. Kanal eksternal, frekuensi, dan opt-in masih perlu diputuskan.

## 12. Permissions dan privacy

- Peran MVP: `admin` dan `user`. Tidak ada role granular per kelas.
- **User** hanya dapat membaca/mengubah data akademik di workspace miliknya.
- **Admin** dapat mengelola akun (buat, ubah peran, reset password, nonaktifkan), menerbitkan broadcast, dan melihat audit log. Admin **tidak** secara otomatis dapat membaca data akademik pengguna lain; akses semacam itu butuh keputusan eksplisit.
- Semua akses diverifikasi server-side. `role` dibaca dari database, bukan dari input klien.
- Data Drive yang disimpan dibatasi pada tautan/ID dan metadata minimum; akses file tetap mengikuti permission Google Drive.
- Jangan membuat folder/file publik secara otomatis.
- Token sesi disimpan sebagai hash, dapat dicabut, dan tidak ditampilkan kembali.
- Pisahkan data personal dari data kelas dengan `workspace_id` dan pemeriksaan membership/role pada fase shared.
- Future role awal yang disarankan: Owner/Admin, Editor/Koordinator, Member/Viewer; permission granular perlu dirumuskan sebelum rilis shared.
- Tetapkan kebijakan retensi, ekspor, penghapusan, dan log sebelum menerima data lebih banyak pengguna.

## 13. Edge cases dan failure states

- Password sementara kedaluwarsa atau sudah dipakai: tolak login dengan pesan generik; admin harus menerbitkan ulang.
- Admin terakhir mencoba menurunkan/menonaktifkan dirinya: tolak dengan pesan yang menjelaskan risiko lockout.
- Folder Drive privat, izin dicabut, tautan salah, file dipindahkan/dihapus, atau kuota/API gagal: pertahankan tugas; tampilkan status dan opsi perbaiki tautan/otorisasi.
- Deadline tanpa waktu, tenggat lewat, zona waktu berubah, atau dua tugas memiliki nama sama: jelaskan aturan tanggal dan identifikasi tugas dengan ID.
- Perubahan jadwal bertumpuk atau berlaku hanya untuk satu tanggal: tampilkan prioritas/urutan; jangan menimpa jadwal reguler tanpa rekam jejak.
- Kuliah dibatalkan seluruhnya: sediakan status dibatalkan, berbeda dari perubahan waktu.
- RPS berubah: pengguna mengganti isi RPS yang sama (1:1 dengan mata kuliah); progres topik yang tersisa perlu ditinjau ulang, bukan dimigrasikan otomatis.
- CPMK/bab dihapus tetapi punya progres/relasi: konfirmasi dampak dan hindari orphan data.
- Pengguna offline atau permintaan gagal: pertahankan input bila memungkinkan, beri retry yang aman dan jangan membuat duplikasi.
- Sesi kedaluwarsa di tengah pengisian form: jangan kehilangan input; arahkan login ulang lalu pulihkan.
- Notifikasi gagal/duplikat: status pengiriman, retry idempoten, dan preferensi opt-out.
- Akun dinonaktifkan: sesi aktif dicabut seketika; login berikutnya ditolak dengan pesan generik.
- Akun dihapus atau akses workspace dicabut (future): aturan kepemilikan dan retensi harus eksplisit.

## 14. MVP success metrics

Baseline belum tersedia. Ukur setelah pilot dengan persetujuan pengguna.

- Aktivasi: persentase pengguna yang membuat ≥1 mata kuliah, ≥1 tugas, dan menghubungkan setidaknya satu referensi Drive pada minggu pertama.
- Retensi penggunaan: pengguna aktif mingguan dan jumlah minggu penggunaan berulang.
- Ketercakupan: porsi tugas aktif yang memiliki deadline/status; porsi mata kuliah aktif dengan jadwal atau RPS tercatat.
- Ketepatan: jumlah deadline terlewat yang dilaporkan; pengguna menyadari perubahan jadwal sebelum waktu kuliah.
- Jangkauan broadcast: porsi pengguna aktif yang membaca pengumuman admin dalam 7 hari.
- Keberhasilan alur: waktu untuk menemukan tugas berikutnya dan membuka file terkait pada uji kegunaan.
- Keandalan: tingkat kegagalan simpan, login, dan integrasi/notifikasi (jika ada).
- Target numerik ditetapkan setelah baseline dan pilot; jangan menetapkan angka tanpa data awal.

## 15. Risks dan mitigasi

| Risiko | Dampak | Mitigasi awal |
|---|---|---|
| Bug pada auth kustom (rate limit, sesi, reset) | Akun diambil alih | Test keamanan eksplisit, Argon2id, rate limit, lockout, revoke sesi, review kode auth terpisah. |
| Password sementara bocor lewat kanal chat | Akses tidak sah | Tampil sekali, berlaku 72 jam, wajib ganti saat login pertama, audit pembuatan akun. |
| Admin disalahgunakan atau akunnya diambil alih | Broadcast menyesatkan banyak pengguna | Audit log, konfirmasi sebelum terbit, batasi jumlah admin, aktifkan revoke sesi. |
| Google OAuth/scopes membebani pengguna dan proses review | Integrasi terlambat atau ditolak pengguna | Mulai dengan tautan manual; validasi kebutuhan sebelum API; minta scope minimum. |
| Pengguna harus memasukkan data berulang | Adopsi rendah | Form cepat, impor bertahap, dan tautkan sumber; evaluasi otomasi setelah pilot. |
| Jadwal salah/terlambat diperbarui | Pengguna datang di waktu/lokasi salah | Tampilkan tanggal efektif, nilai lama/baru, timestamp, dan sumber perubahan. |
| Data Drive atau tugas sensitif terekspos | Risiko privasi | Isolasi workspace, least privilege, token aman, dan review izin. |
| Supabase free tier auto-pause | Aplikasi tidak dapat diakses saat dibutuhkan | Catat prosedur bangunkan proyek; evaluasi tier berbayar bila pemakaian naik. |
| RPS memiliki format beragam | Impor otomatis keliru | MVP input manual; ekstraksi future selalu perlu review pengguna. |
| Ambisi scope terlalu besar | MVP terlambat | Prioritaskan CRUD inti, dashboard, tautan Drive, perubahan jadwal, struktur materi. |

## 16. Rekomendasi teknis awal

- **Stack terkunci:** Next.js (App Router, TypeScript) untuk UI, Rust + Axum untuk API, PostgreSQL untuk data.
- **Database:** Supabase Cloud sebagai PostgreSQL terkelola. Tidak memakai Supabase Auth, SDK, anon key, atau PostgREST. Role `anon`/`authenticated` dicabut aksesnya dan RLS di-set deny-all; otorisasi sepenuhnya di backend.
- **Auth:** implementasi kustom di Rust. Argon2id dengan parameter OWASP, salt per pengguna, rehash saat login. Sesi opaque berbasis cookie, hash token di database, rate limit dan lockout.
- **Migrasi:** `sqlx migrate` sebagai satu-satunya sumber skema. Pooler transaksi memerlukan `statement_cache_capacity=0`.
- **Data akademik:** semua baris membawa `workspace_id`; satu workspace personal per akun pada MVP.
- **Waktu:** simpan UTC (`timestamptz`), kirim/render dengan zona IANA pengguna.
- **Drive:** tautan manual di MVP; adapter integrasi terpisah bila API dipakai.
- **Notifikasi:** mulai in-app; antrean/outbox dan idempotency key hanya bila pengiriman eksternal masuk scope.
- **Deployment:** `app.domain.com` dan `api.domain.com`; cookie `__Secure-session` dengan `Domain=.domain.com`; CORS origin eksplisit dengan credentials.
- **Operasional:** logging terstruktur tanpa data sensitif, backup/restore, dan ekspor data sebelum penggunaan luas.

## 17. Pertanyaan terbuka

1. ~~Apakah produk hanya untuk penggunaan pribadi sendiri atau akan dipakai beberapa akun sejak pilot?~~ **Terjawab:** beberapa akun sejak pilot, skala kecil, dengan peran admin/user.
2. Apakah "mengumpulkan tugas di folder Drive" berarti mengindeks file secara otomatis, mencatat tautan manual, atau mengelola proses submit ke dosen? **Sementara:** tautan manual.
3. Folder Drive sudah tersusun per mata kuliah/tugas? Apakah aplikasi boleh meminta akses API ke folder tersebut? **Sementara:** tidak, tautan saja.
4. Apa sumber perubahan jadwal: input sendiri, broadcast dosen yang diteruskan, kalender, atau kanal lain? Siapa yang berhak menerbitkan perubahan resmi jika shared?
5. Kanal broadcast yang diinginkan: hanya dalam aplikasi, email, push, Google Calendar, atau integrasi pesan lain? **Sementara:** dalam aplikasi untuk MVP.
6. ~~Apakah deadline wajib memiliki jam, atau cukup tanggal? Apa default zona waktunya?~~ **Terjawab:** tanggal wajib, jam opsional; tanpa jam berarti 23:59 waktu lokal pengguna (D-012).
7. RPS/CPMK: apakah cukup dicatat manual, atau harus impor dari PDF/Word? Apakah ada contoh format?
8. ~~Apakah tugas membutuhkan status "dikumpulkan" saja atau bukti/tautan versi akhir dan tanggal pengumpulan?~~ **Terjawab:** status `dikumpulkan` + `completed_at` saja; tidak ada tautan bukti khusus, tautan Drive sudah tersedia terpisah (D-015).
9. ~~Apakah akun/login dan sinkronisasi antar perangkat menjadi syarat MVP?~~ **Terjawab:** ya, login wajib dan sesi berlaku lintas perangkat.
10. Target platform hosting, anggaran, bahasa antarmuka, dan preferensi stack apa yang sudah ada? **Sebagian terjawab:** Next.js + Rust + Supabase, subdomain terpisah. Anggaran dan bahasa antarmuka belum.
11. Berapa lama data/notifikasi perlu disimpan dan apakah perlu ekspor/penghapusan akun pada MVP?
12. Bagaimana definisi sukses untuk pilot awal dan berapa pengguna yang akan mengujinya?
13. Apakah admin boleh membaca data akademik pengguna lain, atau hanya mengelola akun dan broadcast?

## 18. Keputusan sementara yang direkomendasikan

- MVP multi-pengguna skala kecil dengan input manual dan tautan Drive.
- Peran `admin` dan `user`; admin mengelola akun dan broadcast global, bukan data akademik pengguna.
- Auth kustom di Rust dengan Argon2id; Supabase hanya sebagai PostgreSQL.
- Akun dibuat admin dengan password sementara; tanpa SMTP sampai kebutuhan email terkonfirmasi.
- Gunakan workspace sebagai batas kepemilikan data sejak skema awal.
- Simpan perubahan jadwal sebagai rekam perubahan yang dapat dibatalkan, bukan overwrite tanpa riwayat.
- Perlakukan email/push/broadcast eksternal, impor RPS otomatis, dan shared class sebagai future scope sampai kebutuhan dan permission dijelaskan.
- Validasi pertanyaan terbuka 2–8, 11–13 sebelum mengunci requirement implementasi lebih jauh.
