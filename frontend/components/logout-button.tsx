"use client";

import { useRouter } from "next/navigation";
import { useState } from "react";

import { buttonClass } from "@/components/ui/button";
import { logout } from "@/lib/api";

export function LogoutButton() {
  const router = useRouter();
  const [pending, setPending] = useState(false);

  async function handleLogout() {
    setPending(true);

    try {
      await logout();
    } catch {
      // Sesi mungkin sudah berakhir; tetap arahkan ke halaman masuk.
    }

    router.replace("/login");
    router.refresh();
  }

  return (
    <button
      type="button"
      onClick={handleLogout}
      disabled={pending}
      className={buttonClass("quiet", "sm")}
    >
      {pending ? "Keluar…" : "Keluar"}
    </button>
  );
}
