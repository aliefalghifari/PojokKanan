"use client";

import { useRef, useState } from "react";
import { useRouter } from "next/navigation";

import { buttonClass } from "@/components/ui/button";
import {
  ApiRequestError,
  type AdminUser,
  type TemporaryPasswordResponse,
  type UserRole,
  changeAdminUserRole,
  createAdminUser,
  resetAdminUserPassword,
  setAdminUserActive,
} from "@/lib/api";
import { adminErrorMessage } from "@/lib/admin-messages";

type UserAdminProps = {
  initialUsers: AdminUser[];
  timezone: string;
};

function formatDateTime(value: string, timezone: string): string {
  return new Intl.DateTimeFormat("id-ID", {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: timezone,
  }).format(new Date(value));
}

export function UserAdmin({ initialUsers, timezone }: UserAdminProps) {
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [role, setRole] = useState<UserRole>("user");
  const [emailError, setEmailError] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [temporary, setTemporary] =
    useState<TemporaryPasswordResponse | null>(null);
  const [copied, setCopied] = useState(false);

  const emailRef = useRef<HTMLInputElement>(null);
  const formErrorRef = useRef<HTMLParagraphElement>(null);

  function showError(error: unknown) {
    setFormError(adminErrorMessage(error));

    if (error instanceof ApiRequestError && error.status === 401) {
      router.replace("/login");
    }

    requestAnimationFrame(() => formErrorRef.current?.focus());
  }

  async function handleCreate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();

    if (creating) {
      return;
    }

    setFormError(null);

    const normalized = email.trim();

    if (!normalized.includes("@") || normalized.length < 3) {
      setEmailError("Masukkan alamat email yang valid.");
      emailRef.current?.focus();
      return;
    }

    setEmailError(null);
    setCreating(true);

    try {
      const result = await createAdminUser(normalized, role);
      setTemporary(result);
      setCopied(false);
      setEmail("");
      setRole("user");
      router.refresh();
    } catch (error) {
      showError(error);
    } finally {
      setCreating(false);
    }
  }

  async function handleRoleChange(user: AdminUser) {
    const nextRole: UserRole = user.role === "admin" ? "user" : "admin";
    const confirmed = window.confirm(
      `Ubah peran ${user.email} menjadi ${nextRole === "admin" ? "admin" : "pengguna"}? Semua sesinya akan dikeluarkan.`,
    );

    if (!confirmed) {
      return;
    }

    setBusyId(user.id);
    setFormError(null);

    try {
      await changeAdminUserRole(user.id, nextRole);
      router.refresh();
    } catch (error) {
      showError(error);
    } finally {
      setBusyId(null);
    }
  }

  async function handleResetPassword(user: AdminUser) {
    const confirmed = window.confirm(
      `Terbitkan password sementara baru untuk ${user.email}? Semua sesinya akan dikeluarkan.`,
    );

    if (!confirmed) {
      return;
    }

    setBusyId(user.id);
    setFormError(null);

    try {
      const result = await resetAdminUserPassword(user.id);
      setTemporary(result);
      setCopied(false);
      router.refresh();
    } catch (error) {
      showError(error);
    } finally {
      setBusyId(null);
    }
  }

  async function handleActiveChange(user: AdminUser) {
    const nextActive = user.status !== "active";
    const confirmed = window.confirm(
      nextActive
        ? `Aktifkan kembali ${user.email}?`
        : `Nonaktifkan ${user.email}? Semua sesinya akan dikeluarkan.`,
    );

    if (!confirmed) {
      return;
    }

    setBusyId(user.id);
    setFormError(null);

    try {
      await setAdminUserActive(user.id, nextActive);
      router.refresh();
    } catch (error) {
      showError(error);
    } finally {
      setBusyId(null);
    }
  }

  async function handleCopy() {
    if (!temporary) {
      return;
    }

    try {
      await navigator.clipboard.writeText(temporary.temporary_password);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div className="mt-6">
      {formError ? (
        <p
          ref={formErrorRef}
          role="alert"
          tabIndex={-1}
          className="mb-5 rounded-md border border-err/30 bg-err/5 px-4 py-3 text-sm text-err"
        >
          {formError}
        </p>
      ) : null}

      {temporary ? (
        <div
          className="mb-6 rounded-lg border border-warn/40 bg-warn/5 p-5"
          role="status"
          aria-live="polite"
        >
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <p className="text-sm font-medium text-ink">
                Password sementara untuk{" "}
                <span className="font-mono text-[13px]">{temporary.user.email}</span>
              </p>
              <p className="mt-1 text-sm text-muted">
                Tampil sekali. Salin sekarang dan serahkan lewat kanal yang
                aman. Kedaluwarsa{" "}
                {formatDateTime(temporary.expires_at, timezone)}.
              </p>
            </div>
            <button
              type="button"
              onClick={() => {
                setTemporary(null);
                setCopied(false);
              }}
              className={buttonClass("quiet", "sm")}
            >
              Tutup
            </button>
          </div>

          <div className="mt-4 flex flex-wrap items-center gap-3">
            <code className="select-all rounded-md border border-warn/40 bg-surface px-3 py-2 font-mono text-[15px] tracking-[0.08em]">
              {temporary.temporary_password}
            </code>
            <button
              type="button"
              onClick={handleCopy}
              className={buttonClass("outline", "sm")}
            >
              {copied ? "Tersalin" : "Salin password"}
            </button>
          </div>
        </div>
      ) : null}

      <form
        onSubmit={handleCreate}
        noValidate
        className="rounded-lg border border-line bg-surface p-5"
      >
        <div className="grid gap-4 md:grid-cols-[minmax(0,1fr)_170px_auto] md:items-end">
          <div>
            <label htmlFor="new-email" className="text-sm font-medium">
              Email akun baru
            </label>
            <input
              ref={emailRef}
              id="new-email"
              name="email"
              type="email"
              inputMode="email"
              autoComplete="off"
              autoCapitalize="none"
              spellCheck={false}
              value={email}
              onChange={(event) => setEmail(event.target.value)}
              aria-invalid={emailError ? true : undefined}
              aria-describedby={emailError ? "new-email-error" : undefined}
              placeholder="nama@kampus.ac.id"
              className="mt-1.5 block w-full rounded-md border border-line-strong bg-surface px-3.5 py-2.5 text-[15px] text-ink placeholder:text-muted/60 transition-colors hover:border-muted/50 focus-visible:border-accent aria-invalid:border-err"
            />
            {emailError ? (
              <p id="new-email-error" className="mt-1.5 text-sm text-err">
                {emailError}
              </p>
            ) : null}
          </div>

          <div>
            <label htmlFor="new-role" className="text-sm font-medium">
              Peran
            </label>
            <select
              id="new-role"
              name="role"
              value={role}
              onChange={(event) => setRole(event.target.value as UserRole)}
              className="mt-1.5 block w-full rounded-md border border-line-strong bg-surface px-3 py-2.5 text-[15px] text-ink transition-colors hover:border-muted/50 focus-visible:border-accent"
            >
              <option value="user">Pengguna</option>
              <option value="admin">Admin</option>
            </select>
          </div>

          <button
            type="submit"
            disabled={creating}
            aria-busy={creating}
            className={`${buttonClass("primary", "md")} w-full md:w-auto`}
          >
            {creating ? "Membuat…" : "Buat akun"}
          </button>
        </div>
        <p className="mt-3 text-sm text-muted">
          Server membuat password sementara 20 karakter. Akun wajib mengganti
          password saat login pertama dan password sementara berlaku 72 jam.
        </p>
      </form>

      <div className="mt-6 overflow-x-auto rounded-lg border border-line bg-surface">
        <table className="w-full min-w-[760px] border-collapse text-left text-sm">
          <caption className="sr-only">
            Daftar akun dan tindakan administrasi
          </caption>
          <thead>
            <tr className="border-b border-line text-xs text-muted">
              <th scope="col" className="px-4 py-3 font-medium">
                Akun
              </th>
              <th scope="col" className="px-4 py-3 font-medium">
                Peran
              </th>
              <th scope="col" className="px-4 py-3 font-medium">
                Status
              </th>
              <th scope="col" className="px-4 py-3 font-medium">
                Akses
              </th>
              <th scope="col" className="px-4 py-3 font-medium">
                Dibuat
              </th>
              <th scope="col" className="px-4 py-3 text-right font-medium">
                Tindakan
              </th>
            </tr>
          </thead>
          <tbody>
            {initialUsers.map((user) => {
              const busy = busyId === user.id;
              const active = user.status === "active";

              return (
                <tr
                  key={user.id}
                  className="border-b border-line last:border-0 align-top"
                >
                  <td className="px-4 py-3">
                    <span className="font-mono text-[13px]">{user.email}</span>
                  </td>
                  <td className="px-4 py-3">
                    <span
                      className={
                        user.role === "admin"
                          ? "inline-flex rounded-full border border-accent/30 bg-accent-soft px-2 py-0.5 text-xs font-medium text-accent"
                          : "inline-flex rounded-full border border-line px-2 py-0.5 text-xs text-muted"
                      }
                    >
                      {user.role === "admin" ? "Admin" : "Pengguna"}
                    </span>
                  </td>
                  <td className="px-4 py-3">
                    <span className="inline-flex items-center gap-1.5">
                      <span
                        aria-hidden="true"
                        className={`size-1.5 rounded-full ${
                          active ? "bg-ok" : "bg-muted/60"
                        }`}
                      />
                      {active ? "Aktif" : "Nonaktif"}
                    </span>
                  </td>
                  <td className="px-4 py-3">
                    {user.must_change_password ? (
                      <span className="text-warn">Wajib ganti password</span>
                    ) : (
                      <span className="text-muted">Sesi normal</span>
                    )}
                  </td>
                  <td className="px-4 py-3 font-mono text-[12px] text-muted">
                    {formatDateTime(user.created_at, timezone)}
                  </td>
                  <td className="px-4 py-3">
                    <div className="flex flex-wrap justify-end gap-2">
                      <button
                        type="button"
                        onClick={() => handleRoleChange(user)}
                        disabled={busy}
                        className={buttonClass("outline", "sm")}
                      >
                        {user.role === "admin"
                          ? "Jadikan pengguna"
                          : "Jadikan admin"}
                      </button>
                      <button
                        type="button"
                        onClick={() => handleResetPassword(user)}
                        disabled={busy}
                        className={buttonClass("outline", "sm")}
                      >
                        Reset password
                      </button>
                      <button
                        type="button"
                        onClick={() => handleActiveChange(user)}
                        disabled={busy}
                        className={`${buttonClass("quiet", "sm")} ${
                          active ? "text-err hover:text-err/80" : ""
                        }`}
                      >
                        {busy ? "Memproses…" : active ? "Nonaktifkan" : "Aktifkan"}
                      </button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
