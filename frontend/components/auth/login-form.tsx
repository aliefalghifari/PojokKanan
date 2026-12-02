"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useRef, useState } from "react";

import { PasswordField } from "@/components/auth/password-field";
import { buttonClass } from "@/components/ui/button";
import { login } from "@/lib/api";
import { loginErrorMessage } from "@/lib/auth-messages";
import { loginSchema } from "@/lib/validation";

type FieldErrors = {
  email?: string;
  password?: string;
};

export function LoginForm() {
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [fieldErrors, setFieldErrors] = useState<FieldErrors>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  const emailRef = useRef<HTMLInputElement>(null);
  const passwordRef = useRef<HTMLInputElement>(null);
  const formErrorRef = useRef<HTMLParagraphElement>(null);

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();

    if (pending) {
      return;
    }

    setFormError(null);

    const parsed = loginSchema.safeParse({ email, password });

    if (!parsed.success) {
      const errors = parsed.error.flatten().fieldErrors;
      setFieldErrors({
        email: errors.email?.[0],
        password: errors.password?.[0],
      });

      if (errors.email?.[0]) {
        emailRef.current?.focus();
      } else {
        passwordRef.current?.focus();
      }

      return;
    }

    setFieldErrors({});
    setPending(true);

    try {
      const { user } = await login(parsed.data.email, parsed.data.password);

      router.replace(
        user.must_change_password ? "/ganti-password" : "/dashboard",
      );
      router.refresh();
    } catch (error) {
      setPending(false);
      setFormError(loginErrorMessage(error));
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
        <div>
          <label htmlFor="email" className="text-sm font-medium">
            Email
          </label>
          <input
            ref={emailRef}
            id="email"
            name="email"
            type="email"
            inputMode="email"
            autoComplete="username"
            autoCapitalize="none"
            spellCheck={false}
            value={email}
            onChange={(event) => setEmail(event.target.value)}
            aria-invalid={fieldErrors.email ? true : undefined}
            aria-describedby={fieldErrors.email ? "email-error" : undefined}
            placeholder="nama@kampus.ac.id"
            className="mt-1.5 block w-full rounded-md border border-line-strong bg-surface px-3.5 py-2.5 text-[15px] text-ink placeholder:text-muted/60 transition-colors hover:border-muted/50 focus-visible:border-accent aria-invalid:border-err"
          />
          {fieldErrors.email ? (
            <p id="email-error" className="mt-1.5 text-sm text-err">
              {fieldErrors.email}
            </p>
          ) : null}
        </div>

        <PasswordField
          id="password"
          label="Password"
          value={password}
          onChange={setPassword}
          autoComplete="current-password"
          error={fieldErrors.password}
          hint="Lupa password? Hubungi admin untuk reset."
          inputRef={passwordRef}
        />

        <button
          type="submit"
          disabled={pending}
          aria-busy={pending}
          className={`${buttonClass("primary", "lg")} w-full`}
        >
          {pending ? "Memeriksa…" : "Masuk"}
        </button>
      </form>

      <p className="mt-6 text-sm text-muted">
        Belum punya akun? Hubungi admin untuk dibuatkan.
      </p>

      <p className="mt-2 text-sm">
        <Link
          href="/"
          className="text-muted underline-offset-4 transition-colors hover:text-ink hover:underline focus-visible:text-ink"
        >
          Kembali ke beranda
        </Link>
      </p>
    </>
  );
}
