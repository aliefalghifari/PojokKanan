export function ScheduleChangePreview() {
  return (
    <figure className="w-full">
      <div className="rounded-xl border border-line bg-surface p-5 shadow-card sm:p-6">
        <div className="flex items-center justify-between gap-4">
          <p className="font-mono text-[11px] uppercase tracking-[0.16em] text-muted">
            Perubahan jadwal
          </p>
          <span className="inline-flex items-center gap-1.5 rounded-full bg-accent-soft px-2.5 py-1 text-[11px] font-medium text-accent">
            <span className="size-1.5 rounded-full bg-accent" aria-hidden="true" />
            Aktif
          </span>
        </div>

        <p className="mt-5 text-sm text-muted">Kamis, 3 Desember</p>

        <div className="mt-1.5 flex flex-wrap items-baseline gap-x-3 gap-y-1">
          <span className="font-mono text-lg tabular-nums text-muted line-through">
            10.00–11.40
          </span>
          <svg
            viewBox="0 0 20 20"
            className="size-4 self-center text-muted"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            aria-hidden="true"
          >
            <path d="M3 10h13M11 5l5 5-5 5" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
          <span className="font-mono text-2xl font-semibold tracking-tight tabular-nums text-accent">
            13.00–14.40
          </span>
        </div>

        <p className="mt-4 text-sm">Dosen berhalangan, sesi dipindah ke sore.</p>

        <div className="mt-5 flex flex-wrap gap-x-4 gap-y-1 border-t border-line pt-4 font-mono text-[11px] text-muted">
          <span>Ruang 2.03</span>
          <span>Dicatat 2 Des</span>
          <span>Riwayat tersimpan</span>
        </div>
      </div>
      <figcaption className="mt-3 text-right font-mono text-[11px] text-muted">
        Contoh tampilan
      </figcaption>
    </figure>
  );
}
