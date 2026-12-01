import { ApiRequestError, getHealth, type Health } from "@/lib/api";

export const dynamic = "force-dynamic";

async function loadHealth(): Promise<
  { ok: true; health: Health } | { ok: false; reason: string }
> {
  try {
    return { ok: true, health: await getHealth(AbortSignal.timeout(1500)) };
  } catch (error) {
    if (error instanceof ApiRequestError) {
      return { ok: false, reason: `${error.status} · ${error.message}` };
    }

    return { ok: false, reason: "API belum berjalan di alamat yang dikonfigurasi." };
  }
}

export default async function HomePage() {
  const result = await loadHealth();

  return (
    <div className="mx-auto flex min-h-dvh max-w-5xl flex-col px-6 py-10 sm:px-8">
      <header className="flex flex-wrap items-baseline justify-between gap-3 border-b border-line pb-5">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Academic Hub</h1>
          <p className="mt-1 text-sm text-muted">
            Pusat pengelolaan aktivitas akademik personal
          </p>
        </div>
        <span className="rounded-full border border-line px-2.5 py-1 font-mono text-xs text-muted">
          scaffold 0.1
        </span>
      </header>

      <main className="grid flex-1 gap-4 py-8 md:grid-cols-5">
        <section className="md:col-span-3 rounded-lg border border-line bg-surface p-6">
          <h2 className="text-sm font-medium text-muted">Status sistem</h2>

          <div className="mt-4 flex items-start gap-3">
            <span
              aria-hidden="true"
              className={`mt-1.5 size-2.5 shrink-0 rounded-full ${
                result.ok ? "bg-ok" : "bg-err"
              }`}
            />
            <div>
              <p className="font-medium">
                {result.ok ? "API terhubung" : "API tidak terjangkau"}
              </p>
              <p className="mt-1 text-sm text-muted">
                {result.ok
                  ? `${result.health.service} v${result.health.version}`
                  : result.reason}
              </p>
            </div>
          </div>

          <dl className="mt-6 grid grid-cols-2 gap-px overflow-hidden rounded-md border border-line bg-line text-sm">
            <div className="bg-surface px-4 py-3">
              <dt className="text-xs text-muted">Frontend</dt>
              <dd className="mt-1 font-mono text-xs">localhost:3000</dd>
            </div>
            <div className="bg-surface px-4 py-3">
              <dt className="text-xs text-muted">Backend</dt>
              <dd className="mt-1 font-mono text-xs">/api/v1/health</dd>
            </div>
          </dl>

          {!result.ok && (
            <p className="mt-4 rounded-md bg-accent-soft px-4 py-3 text-sm">
              Jalankan <code className="font-mono">cargo run -p api</code> dari{" "}
              <code className="font-mono">backend/</code>, lalu muat ulang halaman
              ini.
            </p>
          )}
        </section>

        <section className="md:col-span-2 rounded-lg border border-line bg-surface p-6">
          <h2 className="text-sm font-medium text-muted">Langkah berikutnya</h2>
          <ol className="mt-4 space-y-3 text-sm">
            <li className="flex gap-3">
              <span className="font-mono text-xs text-muted">01</span>
              <span>Jalankan migrasi <code className="font-mono">sqlx migrate run</code></span>
            </li>
            <li className="flex gap-3">
              <span className="font-mono text-xs text-muted">02</span>
              <span>Buat admin pertama lewat binary <code className="font-mono">create-admin</code></span>
            </li>
            <li className="flex gap-3">
              <span className="font-mono text-xs text-muted">03</span>
              <span>Implementasikan endpoint <code className="font-mono">/auth/login</code></span>
            </li>
            <li className="flex gap-3">
              <span className="font-mono text-xs text-muted">04</span>
              <span>Bangun halaman login dan dashboard</span>
            </li>
          </ol>
        </section>
      </main>

      <footer className="border-t border-line pt-5 text-xs text-muted">
        Aturan implementasi: <code className="font-mono">AGENTS.md</code>. Kontrak
        API: <code className="font-mono">docs/api.md</code>.
      </footer>
    </div>
  );
}
