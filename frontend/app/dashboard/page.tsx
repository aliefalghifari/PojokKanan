import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";

import { Brand } from "@/components/brand";
import { LogoutButton } from "@/components/logout-button";
import { buttonClass } from "@/components/ui/button";
import { getSessionUser } from "@/lib/session";

export const metadata: Metadata = {
  title: "Ruang kerja",
};

export default async function DashboardPage() {
  const user = await getSessionUser();

  if (!user) {
    redirect("/login");
  }

  if (user.must_change_password) {
    redirect("/ganti-password");
  }

  const name = user.email.split("@")[0];

  return (
    <div className="flex min-h-dvh flex-col">
      <header className="border-b border-line">
        <div className="mx-auto flex max-w-5xl items-center justify-between gap-4 px-6 py-4 sm:px-8">
          <Brand compact />
          <div className="flex items-center gap-4">
            <span className="hidden text-sm text-muted sm:block">
              {user.email}
            </span>
            <LogoutButton />
          </div>
        </div>
      </header>

      <main className="mx-auto w-full max-w-5xl flex-1 px-6 py-16 sm:px-8">
        <p className="font-mono text-[11px] uppercase tracking-[0.18em] text-muted">
          Ruang kerja
        </p>
        <h1 className="mt-3 text-balance text-4xl font-semibold tracking-[-0.03em]">
          Halo, {name}.
        </h1>
        <p className="mt-3 max-w-[52ch] leading-relaxed text-muted">
          Login, sesi, dan ganti password sudah aktif. Dashboard akademik
          menyusul di tahap berikutnya.
        </p>

        <dl className="mt-10 grid gap-px overflow-hidden rounded-lg border border-line bg-line sm:grid-cols-3">
          <div className="bg-surface px-5 py-4">
            <dt className="text-xs text-muted">Peran</dt>
            <dd className="mt-1 text-sm font-medium">
              {user.role === "admin" ? "Admin" : "Pengguna"}
            </dd>
          </div>
          <div className="bg-surface px-5 py-4">
            <dt className="text-xs text-muted">Zona waktu</dt>
            <dd className="mt-1 font-mono text-sm">{user.timezone}</dd>
          </div>
          <div className="bg-surface px-5 py-4">
            <dt className="text-xs text-muted">Status</dt>
            <dd className="mt-1 text-sm font-medium">Sesi aktif</dd>
          </div>
        </dl>

        <div className="mt-8 flex flex-wrap items-center gap-3">
          <Link href="/" className={buttonClass("outline", "md")}>
            Kembali ke beranda
          </Link>
          <Link href="/ganti-password" className={buttonClass("quiet", "md")}>
            Ganti password
          </Link>
          {user.role === "admin" ? (
            <Link href="/admin" className={buttonClass("quiet", "md")}>
              Panel admin
            </Link>
          ) : null}
        </div>
      </main>
    </div>
  );
}
