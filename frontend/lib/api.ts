const PUBLIC_API_URL =
  process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

/**
 * Di server (SSR) pakai URL internal bila ada, supaya container tidak perlu
 * keluar lewat domain publik. Di browser selalu pakai URL publik.
 */
function baseUrl(): string {
  if (typeof window === "undefined") {
    return process.env.API_INTERNAL_URL ?? PUBLIC_API_URL;
  }

  return PUBLIC_API_URL;
}

type ErrorEnvelope = {
  error?: {
    code?: string;
    message?: string;
    details?: unknown;
  };
};

export class ApiRequestError extends Error {
  readonly code: string;
  readonly status: number;

  constructor(code: string, message: string, status: number) {
    super(message);
    this.name = "ApiRequestError";
    this.code = code;
    this.status = status;
  }
}

export async function apiFetch<T>(
  path: string,
  init: RequestInit = {},
): Promise<T> {
  const headers = new Headers(init.headers);

  if (init.body !== undefined && !headers.has("content-type")) {
    headers.set("content-type", "application/json");
  }

  const response = await fetch(`${baseUrl()}/api/v1${path}`, {
    ...init,
    headers,
    credentials: "include",
  });

  if (!response.ok) {
    let payload: ErrorEnvelope = {};

    try {
      payload = (await response.json()) as ErrorEnvelope;
    } catch {
      // Respons non-JSON (mis. 502 dari proxy) tetap dipetakan ke error generik.
    }

    throw new ApiRequestError(
      payload.error?.code ?? "UNKNOWN",
      payload.error?.message ?? "Permintaan gagal",
      response.status,
    );
  }

  if (response.status === 204) {
    return undefined as T;
  }

  return (await response.json()) as T;
}

export type Health = {
  status: string;
  service: string;
  version: string;
};

export function getHealth(signal?: AbortSignal): Promise<Health> {
  return apiFetch<Health>("/health", { cache: "no-store", signal });
}
