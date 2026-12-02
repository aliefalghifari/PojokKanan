type PreviewStatus = "dikerjakan" | "siap" | "terlewat";

const statusMeta: Record<
  PreviewStatus,
  { label: string; dot: string; text: string }
> = {
  dikerjakan: { label: "Dikerjakan", dot: "bg-accent", text: "text-ink" },
  siap: { label: "Siap", dot: "bg-ok", text: "text-ink" },
  terlewat: { label: "Terlewat", dot: "bg-err", text: "text-err" },
};

const assignments = [
  {
    title: "Laporan praktikum jaringan",
    course: "Jaringan Komputer",
    due: "Kam, 3 Des",
    status: "dikerjakan" as const,
  },
  {
    title: "Revisi makalah etika",
    course: "Filsafat Ilmu",
    due: "Jum, 4 Des",
    status: "siap" as const,
  },
  {
    title: "Kuis kalkulus II",
    course: "Kalkulus II",
    due: "Sel, 1 Des",
    status: "terlewat" as const,
  },
];

export function AssignmentPreview() {
  return (
    <figure className="w-full">
      <div className="overflow-hidden rounded-xl border border-line bg-surface shadow-card">
        <div className="flex items-center justify-between border-b border-line px-5 py-3.5">
          <p className="font-mono text-[11px] uppercase tracking-[0.16em] text-muted">
            Tugas terdekat
          </p>
          <span className="font-mono text-[11px] tabular-nums text-muted">
            3 aktif
          </span>
        </div>

        <ul className="divide-y divide-line">
          {assignments.map((item) => {
            const status = statusMeta[item.status];
            return (
              <li
                key={item.title}
                className="grid gap-2 px-5 py-4 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center sm:gap-6"
              >
                <div className="min-w-0">
                  <p className="truncate text-sm font-medium">{item.title}</p>
                  <p className="mt-0.5 text-xs text-muted">{item.course}</p>
                </div>
                <div className="flex items-center justify-between gap-4 sm:flex-col sm:items-end sm:gap-1">
                  <span className="font-mono text-xs tabular-nums text-muted">
                    {item.due}
                  </span>
                  <span
                    className={`inline-flex items-center gap-1.5 text-xs ${status.text}`}
                  >
                    <span
                      className={`size-1.5 rounded-full ${status.dot}`}
                      aria-hidden="true"
                    />
                    {status.label}
                  </span>
                </div>
              </li>
            );
          })}
        </ul>
      </div>
      <figcaption className="mt-3 text-right font-mono text-[11px] text-muted">
        Contoh tampilan
      </figcaption>
    </figure>
  );
}
