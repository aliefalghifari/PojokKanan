# Dokumentasi

Sumber kebenaran untuk keputusan teknis dan produk PojokKanan / Academic Hub.

| Dokumen | Isi |
|---------|-----|
| `prd.md` | Ruang lingkup produk, requirement, prioritas MVP/future |
| `brief.md` | Konteks desain: tujuan, pengguna, prinsip, metrik, di luar cakupan |
| `design.md` | Token visual, komponen, lantai aksesibilitas, baseline audit, backlog desain |
| `progress.md` | Status implementasi terkini, verifikasi, dan pekerjaan berikutnya |
| `architecture.md` | Gambaran sistem, batas komponen, autentikasi, alur data |
| `api.md` | Kontrak API antara frontend dan backend |
| `database.md` | Rancangan skema database, keputusan, dan SQL migrasi |
| `development.md` | Cara menjalankan, bootstrap admin, dan berkontribusi |
| `decisions.md` | Catatan keputusan teknis beserta alasannya |

Aturan operasional untuk agent ada di `../AGENTS.md`, bukan di folder ini.

## Konvensi

- Satu topik besar = satu file. Jangan menumpuk semuanya di README.
- Setiap keputusan arsitektur ditulis beserta alasannya, bukan hanya hasilnya.
- Dokumen diperbarui bersamaan dengan perubahan kode, bukan setelahnya.
- Gunakan diagram ASCII bila membantu; hindari gambar yang tidak bisa di-diff.
- Jika requirement berubah, perbarui `prd.md` dan catat alasannya di `decisions.md`.
