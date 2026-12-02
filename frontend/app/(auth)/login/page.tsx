import type { Metadata } from "next";
import { redirect } from "next/navigation";

import { AuthShell } from "@/components/auth/auth-shell";
import { LoginForm } from "@/components/auth/login-form";
import { getSessionUser } from "@/lib/session";

export const metadata: Metadata = {
  title: "Masuk",
};

export default async function LoginPage() {
  const user = await getSessionUser();

  if (user) {
    redirect(user.must_change_password ? "/ganti-password" : "/dashboard");
  }

  return (
    <AuthShell
      title="Masuk ke ruang kerja"
      description="Gunakan email dan password yang diberikan admin."
    >
      <LoginForm />
    </AuthShell>
  );
}
