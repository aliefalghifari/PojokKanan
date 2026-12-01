# Dependensi Frontend

Versi di bawah adalah yang benar-benar terpasang di `frontend/package.json` (exact pin). Perbarui tabel ini bersamaan dengan manifest.

## Terpasang — runtime

| Paket | Versi | Alasan |
|-------|-------|--------|
| `next` | 16.4.6 | App Router, SSR/RSC, routing file-based |
| `react` | 19.3.1 | Library UI |
| `react-dom` | 19.3.1 | Renderer DOM |
| `zod` | 4.6.7 | Validasi skema form dan parsing respons API |

## Terpasang — development

| Paket | Versi | Alasan |
|-------|-------|--------|
| `typescript` | 5.9.3 | Type safety; 5.9 dipilih agar tidak memakai jalur TS 7 yang masih baru |
| `tailwindcss` | 4.3.5 | Styling utility-first, tanpa CSS runtime |
| `@tailwindcss/postcss` | 4.3.5 | Plugin PostCSS untuk Tailwind v4 |
| `eslint` | 10.16.0 | Lint |
| `eslint-config-next` | 16.4.6 | Aturan Next.js + TypeScript |
| `@types/node` | 26.6.11 | Tipe Node |
| `@types/react` | 19.3.3 | Tipe React |
| `@types/react-dom` | 19.3.0 | Tipe React DOM |

## Direncanakan (belum dipasang)

| Paket | Alasan |
|-------|--------|
| `prettier` | Formatting konsisten; ditunda sampai aturan style disepakati |
| `vitest` | Unit test komponen |
| `@playwright/test` | E2E alur login dan dashboard |

## Ditolak

| Paket | Alasan tidak dipakai |
|-------|----------------------|
| `@supabase/supabase-js` | Auth dan data lewat backend Rust; tidak ada akses langsung ke Supabase |
| `next-auth` | Sesi dikelola backend Rust, bukan di sisi Next.js |
| library state global (Redux/Zustand) | Skala kecil; server state + `useState` cukup sampai terbukti perlu |
