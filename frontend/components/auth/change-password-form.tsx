"use client";

import { useRouter } from "next/navigation";
import { useRef, useState } from "react";

import { PasswordField } from "@/components/auth/password-field";
import { buttonClass } from "@/components/ui/button";
import { ApiRequestError, changePassword } from "@/lib/api";
import { changePasswordErrorMessage } from "@/lib/auth-messages";
import { changePasswordSchema } from "@/lib/validation";

type FieldErrors = {
  currentPassword?: string;
  newPassword?: string;
  confirmPassword?: string;
};

export function ChangePasswordForm() {
  const router = useRouter();
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [fieldErrors, setFieldErrors] = useState<FieldErrors>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  const currentRef = useRef<HTMLInputElement>(null);
  const newRef = useRef<HTMLInputElement>(null);
  const confirmRef = useRef<HTMLInputElement>(null);
  const formErrorRef = useRef<HTMLParagraphElement>(null);

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();

    if (pending) {
      return;
    }

    setFormError(null);

    const parsed = changePasswordSchema.safeParse({
      currentPassword,
      newPassword,
      confirmPassword,
    });

    if (!parsed.success) {
      const errors = parsed.error.flatten().fieldErrors;
      setFieldErrors({
        currentPassword: errors.currentPassword?.[0],
        newPassword: errors.newPassword?.[0],
        confirmPassword: errors.confirmPassword?.[0],
      });

      if (errors.currentPassword?.[0]) {
        currentRef.current?.focus();
      } else if (errors.newPassword?.[0]) {
        newRef.current?.focus();
      } else {
        confirmRef.current?.focus();
      }

      return;
    }

    setFieldErrors({});
    setPending(true);

    try {
      await changePassword(
        parsed.data.currentPassword,
        parsed.data.newPassword,
      );

      router.replace("/dashboard");
      router.refresh();
    } catch (error) {
      setPending(false);

      if (error instanceof ApiRequestError && error.status === 401) {
        router.replace("/login");
        return;
      }

      const message = changePasswordErrorMessage(error);

      if (
        error instanceof ApiRequestError &&
        (error.status === 400 || error.status === 422)
      ) {
        if (error.status === 422) {
          setFieldErrors({ newPassword: message });
          newRef.current?.focus();
        } else if (/lama/i.test(error.message)) {
          setFieldErrors({ currentPassword: message });
          currentRef.current?.focus();
        } else if (/password/i.test(error.message)) {
          setFieldErrors({ newPassword: message });
          newRef.current?.focus();
        } else {
          setFormError(message);
          requestAnimationFrame(() => formErrorRef.current?.focus());
        }

        return;
      }

      setFormError(message);
      requestAnimationFrame(() => formErrorRef.current?.focus());
    }
  }

  return (
    <>
      {formError ? (
        <p
          ref={formErrorRef}
          role="alert"
          tabIndex={-1}
          className="mt-6 rounded-md border border-err/30 bg-err/5 px-4 py-3 text-sm text-err"
        >
          {formError}
        </p>
      ) : null}

      <form className="mt-8 space-y-5" onSubmit={handleSubmit} noValidate>
        <PasswordField
          id="current-password"
          label="Password saat ini"
          value={currentPassword}
          onChange={setCurrentPassword}
          autoComplete="current-password"
          error={fieldErrors.currentPassword}
          inputRef={currentRef}
        />

        <PasswordField
          id="new-password"
          label="Password baru"
          value={newPassword}
          onChange={setNewPassword}
          autoComplete="new-password"
          error={fieldErrors.newPassword}
          hint="Minimal 12 karakter. Gunakan frasa yang mudah kamu ingat."
          inputRef={newRef}
        />

        <PasswordField
          id="confirm-password"
          label="Ulangi password baru"
          value={confirmPassword}
          onChange={setConfirmPassword}
          autoComplete="new-password"
          error={fieldErrors.confirmPassword}
          inputRef={confirmRef}
        />

        <button
          type="submit"
          disabled={pending}
          aria-busy={pending}
          className={`${buttonClass("primary", "lg")} w-full`}
        >
          {pending ? "Menyimpan…" : "Simpan password"}
        </button>
      </form>

      <p className="mt-6 text-sm text-muted">
        Setelah password diganti, semua sesi di perangkat lain akan dikeluarkan.
      </p>
    </>
  );
}
