# Frontend — Next.js

Aplikasi web PojokKanan.

## Rencana stack

| Komponen | Pilihan |
|----------|---------|
| Framework | Next.js (App Router) |
| Bahasa | TypeScript (strict) |
| Styling | Tailwind CSS |
| Data fetching | Server Components + fetch ke API Rust |
| Testing | Vitest + Playwright |

## Rencana struktur

```
frontend/
├── app/             # Route App Router
│   ├── (public)/    # Halaman publik
│   ├── (auth)/      # Halaman login/register
│   └── api/         # Route handler tipis (proxy bila perlu)
├── components/      # Komponen UI reusable
├── lib/             # Klien API, helper, konfigurasi
├── public/          # Aset statis
└── styles/          # Style global
```

## Batasan

- Tidak menyimpan secret. Semua kredensial sensitif di backend.
- Tidak mengakses database secara langsung — selalu lewat API backend.
- Kontrak API mengikuti `docs/api.md`.
- Versi dependensi dicatat di `../requirements/frontend.md`.

## Perintah (setelah scaffold)

```bash
npm install
npm run dev      # http://localhost:3000
npm run build
npm run lint
```
