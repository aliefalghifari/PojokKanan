const days = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

/**
 * Motif tanda tangan halaman: rail minggu di margin hero. Dekoratif, jadi
 * disembunyikan dari pembaca layar dan tidak mengklaim tanggal apa pun.
 */
export function WeekRail() {
  return (
    <div
      aria-hidden="true"
      className="hidden select-none border-l border-line pl-5 lg:block"
    >
      <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-muted">
        Minggu
      </p>
      <ol className="mt-4 space-y-3.5">
        {days.map((day) => {
          const marked = day === "Rab";
          return (
            <li
              key={day}
              className="flex items-center gap-3 font-mono text-[11px] uppercase tracking-[0.12em]"
            >
              <span
                className={
                  marked
                    ? "size-1.5 rounded-full bg-accent"
                    : "size-1.5 rounded-full bg-line-strong"
                }
              />
              <span className={marked ? "text-ink" : "text-muted/70"}>
                {day}
              </span>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
