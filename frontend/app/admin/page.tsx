import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";

import { AuditLogList } from "@/components/admin/audit-log-list";
import { UserAdmin } from "@/components/admin/user-admin";
import { Brand } from "@/components/brand";
import { LogoutButton } from "@/components/logout-button";
import { buttonClass } from "@/components/ui/button";
import type { AdminUserList, AuditLogList as AuditLogListResponse } from "@/lib/api";
import { getSessionUser, serverApiFetch } from "@/lib/session";

export const metadata: Metadata = {
  title: "Panel admin",
};

export default async function AdminPage() {
  const user = await getSessionUser();

  if (!user) {
    redirect("/login");
  }

  if (user.must_change_password) {
    redirect("/ganti-password");
  }

  if (user.role !== "admin") {
    redirect("/dashboard");
  }

  let users: AdminUserList["users"] = [];
  let logs: AuditLogListResponse["logs"] = [];
  let loadError = false;

  try {
    const [userList, auditList] = await Promise.all([
      serverApiFetch<AdminUserList>("/admin/users"),
      serverApiFetch<AuditLogListResponse>("/admin/audit-logs?limit=20"),
    ]);

    users = userList.users;
    logs = auditList.logs;
  } catch {
    loadError = true;
  }

  const activeAdmins = users.filter(
    (item) => item.role === "admin" && item.status === "active",
  ).length;

  return (
    <div className="flex min-h-dvh flex-col">
      <header className="border-b border-line">
        <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-6 py-4 sm:px-8">
          <div className="flex items-center gap-6">
            <Brand compact href="/dashboard" />
            <nav aria-label="Navigasi utama" className="hidden items-center gap-5 text-sm sm:flex">
              <Link
                href="/dashboard"
                className="text-muted transition-colors hover:text-ink"
              >
                Ruang kerja
              </Link>
              <span aria-current="page" className="font-medium">
                Panel admin
              </span>
            </nav>
          </div>
          <div className="flex items-center gap-4">
            <span className="hidden text-sm text-muted sm:block">
              {user.email}
            </span>
            <LogoutButton />
          </div>
        </div>
      </header>

      <main className="mx-auto w-full max-w-6xl flex-1 px-6 py-12 sm:px-8">
        <p className="font-mono text-[11px] uppercase tracking-[0.18em] text-muted">
          Admin
        </p>
        <div className="mt-3 flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 className="text-balance text-3xl font-semibold tracking-[-0.025em] sm:text-4xl">
              Kelola akses ruang kerja
            </h1>
            <p className="mt-3 max-w-[56ch] leading-relaxed text-muted">
              Buat akun, atur peran, dan terbitkan password sementara. Setiap
              tindakan tercatat di jejak audit.
            </p>
          </div>
          <p className="font-mono text-[12px] text-muted tabular-nums">
            {users.length} akun · {activeAdmins} admin aktif
          </p>
        </div>

        {loadError ? (
          <div className="mt-8 rounded-lg border border-err/30 bg-err/5 px-5 py-6">
            <p className="text-sm text-err">
              Data admin tidak bisa dimuat. Server mungkin sedang tidak
              tersedia.
            </p>
            <Link
              href="/admin"
              className={`${buttonClass("outline", "sm")} mt-4`}
            >
              Muat ulang
            </Link>
          </div>
        ) : (
          <>
            <section aria-labelledby="akun-heading" className="mt-10">
              <h2 id="akun-heading" className="text-xl font-semibold tracking-tight">
                Akun
              </h2>
              <UserAdmin initialUsers={users} timezone={user.timezone} />
            </section>

            <section aria-labelledby="audit-heading" className="mt-14">
              <div className="flex flex-wrap items-baseline justify-between gap-2">
                <h2
                  id="audit-heading"
                  className="text-xl font-semibold tracking-tight"
                >
                  Jejak audit
                </h2>
                <p className="text-sm text-muted">20 aktivitas terbaru</p>
              </div>
              <AuditLogList logs={logs} timezone={user.timezone} />
            </section>
          </>
        )}
      </main>
    </div>
  );
}
