# Requirements — Dependensi

Folder ini adalah **inventaris dependensi** proyek: paket apa yang dipakai, versi berapa, dan mengapa dipilih.

## Mengapa manifest tidak dipindah ke sini

`package.json` dan `Cargo.toml` harus berada di root aplikasinya karena `npm`/`cargo` mencarinya di sana. Memindahkannya akan merusak resolusi modul dan perintah build.

Karena itu pembagiannya:

| File | Peran |
|------|-------|
| `frontend/package.json` | Manifest yang dieksekusi npm, versi exact |
| `frontend/package-lock.json` | Kunci resolusi dependensi |
| `backend/Cargo.toml` | Workspace manifest, versi caret per minor |
| `backend/Cargo.lock` | Kunci resolusi crate |
| `requirements/frontend.md` | Daftar paket + versi + alasan, mudah dibaca |
| `requirements/backend.md` | Daftar crate + versi + alasan |

Jika nanti ada tooling Python atau sistem lain yang memang memakai `requirements.txt`, file tersebut diletakkan di sini.

## Aturan versi

- Frontend: pin versi **exact** di `package.json`, commit `package-lock.json`.
- Backend: caret pada minor (`0.8.9` = `^0.8.9`) di `Cargo.toml`; `Cargo.lock` yang mengunci versi aktual dan wajib di-commit.
- Setiap penambahan dependensi wajib disertai satu baris alasan di file `.md` terkait.
- Kenaikan versi mayor/minor diperiksa manual, bukan otomatis oleh bot.
- Audit berkala: `npm audit` dan `cargo audit`.
