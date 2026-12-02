import Link from "next/link";

import { Brand } from "@/components/brand";

export function SiteFooter() {
  return (
    <footer className="border-t border-line">
      <div className="mx-auto flex max-w-6xl flex-col gap-6 px-6 py-10 sm:px-8 md:flex-row md:items-center md:justify-between">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:gap-4">
          <Brand compact />
          <span className="hidden h-4 w-px bg-line sm:block" aria-hidden="true" />
          <p className="text-sm text-muted">Ruang kerja akademik personal.</p>
        </div>

        <nav aria-label="Navigasi footer">
          <Link
            href="/login"
            className="text-sm font-medium text-muted transition-colors hover:text-ink focus-visible:text-ink"
          >
            Masuk
          </Link>
        </nav>
      </div>
    </footer>
  );
}
