import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";

import { AuthShell } from "@/components/auth/auth-shell";
import { ChangePasswordForm } from "@/components/auth/change-password-form";
import { getSessionUser } from "@/lib/session";

export const metadata: Metadata = {
  title: "Ganti password",
};

export default async function ChangePasswordPage() {
  const user = await getSessionUser();

  if (!user) {
    redirect("/login");
  }

  return (
    <AuthShell
      title={
        user.must_change_password
          ? "Ganti password sementara"
          : "Ganti password"
      }
      description={
        user.must_change_password
          ? "Password sementara berlaku 72 jam. Ganti sekarang sebelum masuk ke ruang kerja."
          : "Masukkan password saat ini, lalu pilih password baru."
      }
      footer={
        user.must_change_password ? undefined : (
          <Link
            href="/dashboard"
            className="text-sm text-muted underline-offset-4 transition-colors hover:text-ink hover:underline focus-visible:text-ink"
          >
            Kembali ke ruang kerja
          </Link>
        )
      }
    >
      <ChangePasswordForm />
    </AuthShell>
  );
}
