# Design — Academic Hub

Sumber kebenaran untuk keputusan visual, sistem token, dan standar
aksesibilitas frontend. Dokumen ini menjelaskan **apa yang sudah ada** dan
**apa yang masih kurang**; konteks desain ada di `docs/brief.md`.

Status: 3 Desember 2026 — auth + panel admin. Stack: Next.js 16 App Router,
React 19, Tailwind 4 (`@theme inline`), tanpa design-system library.

## 1. Craft intent

- **Surface:** aplikasi produk (bukan marketing) dengan satu permukaan
  marketing di `/`. Bahasa visual: tenang, editorial-teknis, earthy.
- **Signature bet:** rail minggu mono di margin hero + grid kalender samar di
  panel auth. Satu motif, dipakai konsisten di dua permukaan.
- **Variance:** rendah di produk (4/10), sedang di landing (6/10).
  Kerapian grid lebih penting daripada komposisi eksperimental.
- **Kepadatan:** sedang (5/10) — satu ide per blok, jarak lega di landing,
  tabel padat hanya di `/admin`.

## 2. Token (sebagaimana dibangun, `app/globals.css`)

### Warna — semantik, bukan primitif bertingkat

| Token | Light | Dark | Peran |
|---|---|---|---|
| `--canvas` | `#f6f5f1` | `#12120f` | latar halaman |
| `--surface` | `#ffffff` | `#1a1a16` | kartu, input, header |
| `--surface-muted` | `#efeee7` | `#201f1a` | panel auth, area sunken |
| `--ink` | `#191917` | `#ecebe4` | teks utama |
| `--muted` | `#67675f` | `#9b9a90` | teks sekunder |
| `--line` | `#e3e1da` | `#2c2c26` | border dekoratif |
| `--line-strong` | `#cfccc1` | `#3d3c33` | border kontrol |
| `--accent` | `#11543f` | `#7fc3a4` | brand, CTA, fokus |
| `--accent-ink` | `#f4faf6` | `#0d1a14` | teks di atas aksen |
| `--accent-soft` | `#e4efe8` | `#1d2b24` | badge, seleksi |
| `--ok / --warn / --err` | `#116b4a / #8a5a00 / #9d2c1f` | `#6fbf95 / #d9a441 / #e0786c` | status saja |

Aturan pakai:

- Aksen maksimal 3–5 penempatan per viewport di atas fold (brand mark, CTA,
  satu indikator aktif).
- Warna non-aksen hanya untuk status, tidak untuk dekorasi.
- Dark mode mengikuti `prefers-color-scheme`; belum ada toggle manual.

### Tipografi

- **Display + body:** `ui-sans-serif` → system stack. **Metadata:** `ui-monospace`.
- Skala terpakai: 10 / 11 / 12 / 13 / 14 / 15 / 16 / 18 / 24 / 30 / 36 / 48
  dan hero `clamp(2.6rem, 7.2vw, 5rem)`.
- Bobot: 400, 500, 600.
- Tracking: `-0.045em` hero, `-0.03em` h1/h2, `0.08em` password sementara,
  `0.12–0.2em` eyebrow mono.
- Angka dan waktu memakai `tabular-nums`.

### Bentuk, bayangan, gerak

- Radius: 6px kontrol, 8px kartu/tabel, 12px kartu preview, pill untuk badge.
  Satu nilai off-scale: brand mark 10px.
- Bayangan dua lapis (`--shadow-card`, `--shadow-raised`), hanya di kartu
  preview; di dark mode kekuatannya perlu diganti border ring.
- Gerak: `enter-up` 340ms `cubic-bezier(.16,1,.3,1)` + delay 90ms; hover
  150ms; `active:translate-y-px`; semua animasi dipangkas oleh
  `prefers-reduced-motion`.

## 3. Layout

- Container: `max-w-6xl` (marketing, admin), `max-w-5xl` (dashboard),
  gutter `px-6` / `sm:px-8`.
- Landing: hero `type-only`, ritme 96–128px antar section, garis `border-y`
  sebagai pemisah, grid asimetris `1.15fr/0.85fr` dan `0.7fr/1.3fr`.
- Auth: dua kolom `1.05fr/0.95fr`; panel kiri tinted + motif; kolom form
  `max-w-[380px]` di tengah vertikal.
- Produk: header sticky sederhana, konten satu kolom, tanpa sidebar.

## 4. Komponen dan state

| Komponen | Aturan | State yang wajib ada |
|---|---|---|
| `buttonClass` | primary solid, outline, quiet; 36/44/48px | hover, focus-visible, active, disabled, pending |
| Input / select | border `line-strong`, fokus `accent` + outline | rest, hover, focus, invalid, disabled |
| `PasswordField` | label + hint + error, toggle 36px `aria-pressed` | tersembunyi, terlihat, error |
| Tabel akun | `th scope`, caption `sr-only`, min-w 760, scroll horizontal | kosong, memuat, aksi per baris |
| Banner password sementara | tint warn, `role="status"`, tampil sekali | tampil, tersalin, ditutup |
| Audit list | `time[datetime]`, mono, tabular-nums | kosong, terisi |
| Auth shell | panel dekoratif aria-hidden + form | mobile (tanpa panel), desktop |

## 5. Lantai aksesibilitas

Target: **WCAG 2.2 AA** untuk kontrak, APCA untuk teks isi.

| Pemeriksaan | Status |
|---|---|
| Nama aksesibel pada semua kontrol (label, `aria-label` ikon) | Lulus |
| Fokus terlihat (`:focus-visible` global 2px aksen) | Lulus |
| Keyboard: semua kontrol native `button`/`a`/`input` | Lulus |
| Error field: `aria-describedby` + `aria-invalid` + fokus ke error | Lulus |
| Status tidak warna-saja (titik + teks) | Lulus |
| `prefers-reduced-motion` | Lulus |
| `lang="id"`, `theme-color` light/dark | Lulus |
| Skip link | Sebagian (landing saja) |
| Contrast teks sekunder | Lulus (muted 5.2:1 di canvas) |
| Contrast batas kontrol | **Gagal** (1.6:1) |
| Contrast placeholder | **Gagal** (≈2.5:1) |
| Target sentuh 44px | **Gagal** (36px pada `sm`) |
| Font input ≥16px (anti-zoom iOS) | **Gagal** (15px) |

## 6. Baseline audit (3 Des 2026)

| Severity | Temuan | Lokasi |
|---|---|---|
| Critical | Batas input 1.6:1 light & dark — gagal 1.4.11 | `app/globals.css:10,30`; `components/auth/login-form.tsx:106` |
| Critical | Audit menampilkan UUID target, bukan email | `components/admin/audit-log-list.tsx:60` |
| Warning | Placeholder 2.5:1 | `login-form.tsx:106`; `user-admin.tsx:258` |
| Warning | Input 15px → zoom iOS | `login-form.tsx:106`; `password-field.tsx:18` |
| Warning | Target sentuh 36px | `ui/button.tsx:15`; `password-field.tsx:96` |
| Warning | `window.confirm` untuk aksi destruktif | `admin/user-admin.tsx:93,115,140` |
| Warning | Tanpa konfirmasi sukses pasca-aksi | `user-admin.tsx:104-160` |
| Warning | Kegagalan salin senyap | `user-admin.tsx:168-173` |
| Warning | Tidak ada `error.tsx` / `not-found.tsx` / `loading.tsx` | `app/` |
| Warning | Dua shell berbeda; kelas input diduplikasi 4× | `app/dashboard/page.tsx:29`; `admin/page.tsx:54` |
| Warning | Copy internal di dashboard | `app/dashboard/page.tsx:48-51` |
| Suggestion | Tipografi tanpa identitas brand | `globals.css:61-63` |
| Suggestion | Skip link hanya di landing | `app/(public)/page.tsx:105` |
| Suggestion | `required` tidak ditandai | `login-form.tsx:92`; `change-password-form.tsx:127` |
| Suggestion | "Sebelum" `h2` vs "Sesudah" `p` | `app/(public)/page.tsx:148,168` |
| Suggestion | Radius brand 10px off-scale | `components/brand.tsx:17` |
| Suggestion | Tanpa favicon / apple-icon | `frontend/app/` |
| Suggestion | Hero `vh`, bukan `dvh` | `app/(public)/page.tsx:116` |

## 7. Backlog desain

**P0 — sebelum data akademik masuk**

1. Naikkan batas kontrol ke ≥3:1 (light & dark), atau beri field latar yang
   berbeda dari canvas.
2. Audit menampilkan email target; UUID hanya di tooltip/aria.
3. Samakan pola konfirmasi: dialog sendiri dengan nama akun + konsekuensi.

**P1 — sebelum dipakai pengguna nyata**

4. Placeholder ≥4.5:1; input 16px; target sentuh 44px pada konteks sentuh.
5. `not-found.tsx`, `error.tsx`, `loading.tsx` untuk app shell.
6. Satu `AppShell` + satu komponen `Input`; hapus duplikasi kelas.
7. Umpan balik sukses untuk ubah peran / nonaktifkan / reset.

**P2 — polish**

8. Identitas tipografi (satu grotesk display + mono data).
9. Skip link di semua halaman; `required`/`aria-required`.
10. Hover baris tabel; favicon; `dvh`.

## 8. Keputusan desain yang belum boleh diasumsikan

Warisan `AGENTS.md` — jangan diputuskan sepihak di UI:

- Apakah deadline wajib menyertakan jam atau tanggal saja (tampilan list
  bergantung pada ini).
- Daftar status tugas final (4 status tersimpan sudah ada; label UI belum).
- Kanal pengingat (in-app saja atau eksternal) — menentukan ada/tidaknya
  badge dan preferensi.
- Format RPS untuk impor.
- Kebijakan retensi dan ekspor data.
