# Design Brief — Academic Hub

Dokumen konteks desain yang dibaca sebelum setiap pekerjaan UI. Setiap
keputusan harus bisa ditelusuri ke salah satu prinsip di bagian 3.

## 1. Tujuan produk

Ruang kerja akademik personal per akun yang menyatukan jadwal kuliah, tugas
beserta tenggat, dan RPS dalam satu tempat — tanpa ruang kelas bersama dan
tanpa pendaftaran publik.

## 2. Pengguna utama

Mahasiswa dengan 4–7 mata kuliah per semester: membuka aplikasi 2–4 kali
sehari di ponsel di sela kelas (30–60 detik, satu tangan) dan sekali di
laptop pada malam hari untuk merapikan tugas. Akun dibuatkan admin, jadi
login pertama selalu lewat password sementara 72 jam.

Pengguna sekunder: admin (staf/dosen) yang membuat akun dan menerbitkan
pengumuman, bekerja di laptop, dan tidak boleh melihat isi akademik pengguna.

## 3. Prinsip (berurut — yang atas menang saat konflik)

1. **Data dulu, hiasan kemudian.** Layar produk dibuka untuk menjawab "apa
   yang harus kukerjakan berikutnya", bukan untuk memamerkan desain. Chrome
   dan dekorasi kalah dari keterbacaan jadwal dan tenggat.
2. **Yang salah lebih buruk daripada yang terlambat.** Aksi yang mengubah
   akses atau mencabut sesi (ubah peran, reset password, nonaktifkan) selalu
   dikonfirmasi, selalu tercatat, dan tidak pernah optimistis di UI.
3. **Setiap aksi meninggalkan jejak yang bisa dibaca manusia.** Audit
   menyebut email dan waktu di zona pengguna, bukan UUID. Kalau admin tidak
   bisa menjawab "siapa, kapan, apa", jejaknya belum selesai.
4. **Satu aksen, satu ruang kerja.** Hijau tua adalah satu-satunya warna
   brand; warna lain hanya status (ok / warn / err). Isolasi workspace adalah
   janji produk, bukan setelan.
5. **Sistem, bukan hiasan.** Metadata, angka, dan waktu memakai mono dan
   `tabular-nums`; status selalu punya teks + bentuk, bukan warna saja.
   Tidak ada gradien dekoratif, emoji ikon, atau mockup yang menyamar
   sebagai tangkapan layar.

## 4. Metrik keberhasilan

- Setelah login, pengguna bisa menyebut tugas terdekat dan jadwal berikutnya
  dalam < 10 detik, tanpa scroll pada lebar 390px.
- Admin bisa membuat akun, menyalin password sementara, dan menutup banner
  dalam < 60 detik, dengan satu konfirmasi yang jelas.
- Tidak ada aksi admin yang berakhir tanpa baris audit yang bisa dipahami.

## 5. Di luar cakupan

- Tidak menampilkan analitik, grafik tren, atau ringkasan statistik.
- Tidak ada ruang kelas bersama, membership, atau role per kelas.
- Tidak ada OAuth, Google Drive API, email, push, atau sinkronisasi kalender.
- Tidak ada pendaftaran publik; akun hanya lahir dari admin.
- Tidak ada toggle tema manual di MVP — tema mengikuti `prefers-color-scheme`.

## 6. Learned constraints

- **2026-12-03** — Palet earthy dipertahankan (canvas `#f6f5f1`, hijau
  `#11543f`); jangan kembali ke biru default. *Alasan:* produk harus terasa
  tenang dan akademik, bukan SaaS generik.
- **2026-12-03** — Eyebrow mono uppercase hanya untuk label metadata 10–11px,
  bukan heading. *Alasan:* tracking lebar di heading terbaca template.
- **2026-12-03** — Preview produk di landing wajib berlabel "Contoh tampilan";
  mockup `<div>` tidak boleh menyamar sebagai screenshot. *Alasan:*
  kejujuran produk lebih penting daripada kesan "sudah jadi".

## 7. Fold class yang sudah dipakai

- **2026-12-03** — `type-only` — beranda. Hero hanya tipografi + rail minggu
  dekoratif; demonstrasi produk sengaja ditunda ke bawah fold.
