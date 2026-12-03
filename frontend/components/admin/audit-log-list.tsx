import type { AuditLog } from "@/lib/api";
import { auditActionLabel } from "@/lib/admin-messages";

type AuditLogListProps = {
  logs: AuditLog[];
  timezone: string;
};

function formatTimestamp(value: string, timezone: string): string {
  return new Intl.DateTimeFormat("id-ID", {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: timezone,
  }).format(new Date(value));
}

function summarise(log: AuditLog): string {
  const role = log.metadata?.role;
  const status = log.metadata?.status;

  if (typeof role === "string" && log.action === "user.role_change") {
    return role === "admin" ? "Peran menjadi admin" : "Peran menjadi pengguna";
  }

  if (typeof role === "string" && log.action === "user.create") {
    return role === "admin" ? "Dibuat sebagai admin" : "Dibuat sebagai pengguna";
  }

  if (typeof status === "string") {
    return status === "active" ? "Status aktif" : "Status nonaktif";
  }

  return "";
}

export function AuditLogList({ logs, timezone }: AuditLogListProps) {
  if (logs.length === 0) {
    return (
      <p className="mt-4 rounded-lg border border-dashed border-line px-5 py-8 text-sm text-muted">
        Belum ada aktivitas admin yang tercatat.
      </p>
    );
  }

  return (
    <ol className="mt-4 divide-y divide-line overflow-hidden rounded-lg border border-line bg-surface">
      {logs.map((log) => {
        const detail = summarise(log);

        return (
          <li
            key={log.id}
            className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1 px-4 py-3 text-sm"
          >
            <div className="min-w-0">
              <span className="font-medium">{auditActionLabel(log.action)}</span>
              {detail ? <span className="text-muted"> · {detail}</span> : null}
              <p className="mt-0.5 truncate font-mono text-[12px] text-muted">
                {log.actor_email ?? "akun terhapus"}
                {log.target_id ? ` → ${log.target_id.slice(0, 8)}…` : ""}
              </p>
            </div>
            <time
              dateTime={log.created_at}
              className="shrink-0 font-mono text-[12px] text-muted tabular-nums"
            >
              {formatTimestamp(log.created_at, timezone)}
            </time>
          </li>
        );
      })}
    </ol>
  );
}
