import Link from "next/link";

type BrandProps = {
  href?: string;
  compact?: boolean;
};

export function Brand({ href = "/", compact = false }: BrandProps) {
  return (
    <Link
      href={href}
      className="inline-flex items-center gap-2.5 rounded-sm text-ink transition-colors hover:text-accent focus-visible:text-accent"
      aria-label="Academic Hub, beranda"
    >
      <span
        aria-hidden="true"
        className="grid size-8 place-items-center rounded-[10px] bg-accent text-accent-ink"
      >
        <svg viewBox="0 0 20 20" className="size-4" fill="currentColor">
          <rect x="2" y="2" width="7" height="7" rx="1.4" />
          <rect x="11" y="2" width="7" height="7" rx="1.4" opacity="0.45" />
          <rect x="2" y="11" width="7" height="7" rx="1.4" opacity="0.45" />
          <rect x="11" y="11" width="7" height="7" rx="1.4" />
        </svg>
      </span>
      <span
        className={
          compact
            ? "text-sm font-semibold tracking-tight"
            : "text-[15px] font-semibold tracking-tight"
        }
      >
        Academic Hub
      </span>
    </Link>
  );
}
