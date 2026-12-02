import type { Metadata } from "next";
import Link from "next/link";

import { AssignmentPreview } from "@/components/marketing/assignment-preview";
import { ScheduleChangePreview } from "@/components/marketing/schedule-change-preview";
import { SiteFooter } from "@/components/marketing/site-footer";
import { SiteHeader } from "@/components/marketing/site-header";
import { WeekRail } from "@/components/marketing/week-rail";
import { buttonClass } from "@/components/ui/button";

export const metadata: Metadata = {
  description:
    "Catat mata kuliah, pantau deadline, dan simpan riwayat perubahan jadwal dalam satu ruang kerja akademik personal.",
};

const scattered = [
  "Jadwal kuliah tenggelam di grup chat",
  "Deadline tersebar di catatan dan spreadsheet",
  "File tugas ada di folder Drive masing-masing",
  "RPS dan CPMK masih berupa PDF",
];

const assignmentPoints = [
  "Empat status: belum mulai, dikerjakan, siap, dikumpulkan.",
  "Tautan Drive menempel di tugas, bukan di catatan terpisah.",
  "Tugas terlewat dihitung dari zona waktu kamu, bukan server.",
];

const workspaceContents = [
  {
    term: "Mata kuliah & jadwal",
    description:
      "Hari, jam, ruang, dan zona waktu untuk setiap mata kuliah yang kamu ambil.",
  },
  {
    term: "Tugas & deadline",
    description:
      "Status, prioritas, tautan Drive, dan waktu pengumpulan dalam satu daftar.",
  },
  {
    term: "RPS, CPMK, bab",
    description:
      "Struktur materi per mata kuliah, dengan progres tiap topik yang bisa diperbarui.",
  },
  {
    term: "Pengumuman",
    description:
      "Broadcast dari admin, tampil di dashboard, dan bisa ditandai sudah dibaca.",
  },
];

function ArrowRight() {
  return (
    <svg
      viewBox="0 0 20 20"
      className="size-4"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      aria-hidden="true"
    >
      <path
        d="M3 10h13M11 5l5 5-5 5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function Check() {
  return (
    <svg
      viewBox="0 0 20 20"
      className="mt-0.5 size-4 shrink-0 text-accent"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      aria-hidden="true"
    >
      <path d="M4 10.5l4 4 8-9" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

function Lock() {
  return (
    <svg
      viewBox="0 0 20 20"
      className="mt-0.5 size-4 shrink-0 text-muted"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      <rect x="4" y="8.5" width="12" height="8" rx="2" />
      <path d="M7 8.5V6.5a3 3 0 016 0v2" strokeLinecap="round" />
    </svg>
  );
}

export default function LandingPage() {
  return (
    <div className="flex min-h-dvh flex-col">
      <a
        href="#main"
        className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-50 focus:rounded-md focus:bg-surface focus:px-4 focus:py-2 focus:text-sm focus:shadow-card"
      >
        Lewati ke konten
      </a>

      <SiteHeader />

      <main id="main" className="flex-1">
        <section className="mx-auto max-w-6xl px-6 sm:px-8">
          <div className="grid gap-8 pb-20 pt-[18vh] sm:pb-24 lg:grid-cols-[76px_minmax(0,1fr)] lg:gap-12 lg:pt-[19vh]">
            <div className="hidden pt-2 lg:block">
              <WeekRail />
            </div>

            <div>
              <h1 className="enter-up max-w-[20ch] text-balance text-[clamp(2.6rem,7.2vw,5rem)] font-semibold leading-[0.98] tracking-[-0.045em]">
                Kuliah, tugas, jadwal. Satu halaman.
              </h1>
              <p className="enter-up-late mt-6 max-w-[46ch] text-base leading-relaxed text-muted sm:text-lg">
                Catat mata kuliah, pantau deadline, dan simpan riwayat perubahan
                jadwal tanpa berpindah aplikasi.
              </p>
              <div className="enter-up-late mt-9">
                <Link href="/login" className={buttonClass("primary", "lg")}>
                  Masuk
                  <ArrowRight />
                </Link>
                <p className="mt-3 text-sm text-muted">
                  Akun dibuat oleh admin. Tidak ada pendaftaran publik.
                </p>
              </div>
            </div>
          </div>
        </section>

        <section
          aria-labelledby="sebelum-sesudah"
          className="border-y border-line bg-surface/60"
        >
          <div className="mx-auto grid max-w-6xl gap-10 px-6 py-14 sm:px-8 lg:grid-cols-[1.15fr_0.85fr] lg:gap-16 lg:py-16">
            <div>
              <h2
                id="sebelum-sesudah"
                className="font-mono text-[11px] uppercase tracking-[0.18em] text-muted"
              >
                Sebelum
              </h2>
              <ul className="mt-5 grid gap-x-8 gap-y-3 sm:grid-cols-2">
                {scattered.map((item) => (
                  <li key={item} className="flex gap-3 text-sm text-muted">
                    <span
                      aria-hidden="true"
                      className="mt-[7px] size-1.5 shrink-0 rounded-full bg-line-strong"
                    />
                    {item}
                  </li>
                ))}
              </ul>
            </div>

            <div className="border-t border-line pt-8 lg:border-l lg:border-t-0 lg:pl-12 lg:pt-0">
              <p className="font-mono text-[11px] uppercase tracking-[0.18em] text-muted">
                Sesudah
              </p>
              <p className="mt-5 text-balance text-2xl font-medium leading-snug tracking-tight">
                Satu ruang kerja per akun: jadwal, tugas, tautan Drive, dan RPS
                yang saling terhubung.
              </p>
            </div>
          </div>
        </section>

        <section
          aria-labelledby="tugas-terdekat"
          className="mx-auto max-w-6xl px-6 pb-12 pt-24 sm:px-8 lg:pb-16 lg:pt-32"
        >
          <div className="grid items-center gap-12 lg:grid-cols-2 lg:gap-20">
            <div>
              <h2
                id="tugas-terdekat"
                className="max-w-[18ch] text-balance text-3xl font-semibold leading-tight tracking-[-0.03em] sm:text-4xl"
              >
                Tenggat yang terlihat sebelum terlambat.
              </h2>
              <p className="mt-4 max-w-[42ch] text-muted">
                Tanggal wajib, jam opsional, dan status yang jelas. Tugas yang
                belum selesai tetap di depan; yang terlewat ditandai, bukan
                disembunyikan.
              </p>
              <ul className="mt-7 divide-y divide-line border-y border-line">
                {assignmentPoints.map((point) => (
                  <li key={point} className="flex gap-3 py-3 text-sm">
                    <Check />
                    <span>{point}</span>
                  </li>
                ))}
              </ul>
            </div>

            <AssignmentPreview />
          </div>
        </section>

        <section
          aria-labelledby="riwayat-jadwal"
          className="mx-auto max-w-6xl px-6 pb-24 pt-12 sm:px-8 lg:pb-32 lg:pt-16"
        >
          <div className="grid items-center gap-12 lg:grid-cols-2 lg:gap-20">
            <div className="lg:order-2">
              <h2
                id="riwayat-jadwal"
                className="max-w-[18ch] text-balance text-3xl font-semibold leading-tight tracking-[-0.03em] sm:text-4xl"
              >
                Jadwal berubah, riwayatnya tetap.
              </h2>
              <p className="mt-4 max-w-[42ch] text-muted">
                Catat jadwal lama, jadwal pengganti, tanggal berlaku, dan
                alasannya. Pembatalan membuat catatan baru, jadi versi sebelumnya
                tidak hilang.
              </p>
              <p className="mt-6 max-w-[42ch] text-sm text-muted">
                Yang berlaku ditandai jelas, jadi kamu tidak perlu menebak dari
                pesan mana pun yang terakhir.
              </p>
            </div>

            <div className="lg:order-1">
              <ScheduleChangePreview />
            </div>
          </div>
        </section>

        <section
          aria-labelledby="isi-ruang-kerja"
          className="border-y border-line bg-surface/60"
        >
          <div className="mx-auto grid max-w-6xl gap-10 px-6 py-20 sm:px-8 lg:grid-cols-[0.7fr_1.3fr] lg:gap-20 lg:py-24">
            <div>
              <h2
                id="isi-ruang-kerja"
                className="text-balance text-3xl font-semibold tracking-[-0.03em]"
              >
                Isi ruang kerjanya.
              </h2>
              <p className="mt-4 max-w-[34ch] text-sm text-muted">
                Empat hal yang biasanya tersebar, disimpan dalam satu tempat yang
                sama.
              </p>
              <p className="mt-8 flex max-w-[38ch] items-start gap-3 text-sm text-muted">
                <Lock />
                <span>
                  Satu akun, satu ruang kerja. Data akademik tidak dibagi antar
                  pengguna.
                </span>
              </p>
            </div>

            <dl className="divide-y divide-line border-y border-line">
              {workspaceContents.map((row) => (
                <div
                  key={row.term}
                  className="grid gap-1 py-4 sm:grid-cols-[minmax(0,0.8fr)_minmax(0,1.2fr)] sm:gap-6"
                >
                  <dt className="text-sm font-medium">{row.term}</dt>
                  <dd className="text-sm text-muted">{row.description}</dd>
                </div>
              ))}
            </dl>
          </div>
        </section>

        <section className="mx-auto max-w-6xl px-6 py-24 sm:px-8 lg:py-28">
          <div className="flex flex-col gap-8 border-t border-line pt-12 lg:flex-row lg:items-end lg:justify-between">
            <div>
              <h2 className="max-w-[15ch] text-balance text-4xl font-semibold tracking-[-0.035em] sm:text-5xl">
                Mulai dari jadwal minggu ini.
              </h2>
              <p className="mt-4 max-w-[42ch] text-muted">
                Masuk dengan akun yang diberikan admin. Belum punya akun?
                Hubungi admin untuk dibuatkan.
              </p>
            </div>
            <Link href="/login" className={buttonClass("outline", "lg")}>
              Masuk
              <ArrowRight />
            </Link>
          </div>
        </section>
      </main>

      <SiteFooter />
    </div>
  );
}
