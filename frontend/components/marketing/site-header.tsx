import Link from "next/link";

import { Brand } from "@/components/brand";

export function SiteHeader() {
  return (
    <header className="sticky top-0 z-30 border-b border-line bg-canvas/85 backdrop-blur-sm">
      <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-4 sm:px-8">
        <Brand compact />
        <nav aria-label="Navigasi utama">
          <Link
            href="/login"
            className="inline-flex min-h-9 items-center rounded-md px-1 text-sm font-medium text-muted transition-colors hover:text-ink focus-visible:text-ink"
          >
            Masuk
          </Link>
        </nav>
      </div>
    </header>
  );
}
