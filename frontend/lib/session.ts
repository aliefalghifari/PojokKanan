import { cookies } from "next/headers";

import { apiFetch, type AuthResponse, type AuthUser } from "./api";

/**
 * Sesi disimpan di cookie yang di-set backend. Cookie itu berlaku untuk host
 * yang sama (dev) atau domain yang sama (produksi), jadi server Next.js bisa
 * meneruskannya ke API saat SSR.
 */
export async function getSessionUser(): Promise<AuthUser | null> {
  const cookieStore = await cookies();
  const cookieHeader = cookieStore.toString();

  if (!cookieHeader) {
    return null;
  }

  try {
    const { user } = await apiFetch<AuthResponse>("/auth/me", {
      cache: "no-store",
      headers: { cookie: cookieHeader },
    });

    return user;
  } catch {
    // API mati atau sesi tidak valid: halaman auth tetap bisa dirender.
    return null;
  }
}

/**
 * Meneruskan cookie sesi ke API dari Server Component. Dipakai halaman yang
 * butuh data awal sebelum render, misalnya panel admin.
 */
export async function serverApiFetch<T>(
  path: string,
  init: RequestInit = {},
): Promise<T> {
  const cookieStore = await cookies();
  const headers = new Headers(init.headers);

  if (cookieStore.size > 0) {
    headers.set("cookie", cookieStore.toString());
  }

  return apiFetch<T>(path, {
    ...init,
    headers,
    cache: "no-store",
  });
}
