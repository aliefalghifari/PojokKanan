import { Brand } from "@/components/brand";

import { AuthPanel } from "./auth-panel";

type AuthShellProps = {
  title: string;
  description?: string;
  children: React.ReactNode;
  footer?: React.ReactNode;
};

export function AuthShell({
  title,
  description,
  children,
  footer,
}: AuthShellProps) {
  return (
    <div className="min-h-dvh lg:grid lg:grid-cols-[1.05fr_0.95fr]">
      <AuthPanel />

      <main className="flex min-h-dvh flex-col justify-center px-6 py-12 sm:px-10">
        <div className="mx-auto w-full max-w-[380px]">
          <div className="lg:hidden">
            <Brand compact />
          </div>

          <div className="mt-10 lg:mt-0">
            <h1 className="text-balance text-3xl font-semibold tracking-[-0.03em]">
              {title}
            </h1>
            {description ? (
              <p className="mt-2 text-sm leading-relaxed text-muted">
                {description}
              </p>
            ) : null}

            {children}
          </div>

          <div className="mt-10 border-t border-line pt-5 text-xs leading-relaxed text-muted lg:hidden">
            Data akademik hanya bisa diakses pemilik akun. Admin mengelola akun
            dan pengumuman, bukan isi mata kuliah.
          </div>

          {footer ? <div className="mt-6">{footer}</div> : null}
        </div>
      </main>
    </div>
  );
}
