import { Brand } from "@/components/brand";

const cells = Array.from({ length: 35 }, (_, index) => index);
const filled = new Set([2, 4, 9, 10, 15, 17, 23, 24, 30, 32]);

/**
 * Motif tanda tangan panel auth: grid minggu samar. Dekoratif, bukan tangkapan
 * layar produk, jadi tidak menyamar sebagai data sungguhan.
 */
export function AuthPanel() {
  return (
    <aside className="relative hidden min-h-dvh flex-col justify-between overflow-hidden border-r border-line bg-surface-muted p-12 lg:flex xl:p-14">
      <Brand compact />

      <div className="relative max-w-[420px]">
        <div
          aria-hidden="true"
          className="grid grid-cols-7 gap-px overflow-hidden rounded-lg border border-line bg-line"
        >
          {cells.map((cell) => (
            <div
              key={cell}
              className={
                filled.has(cell)
                  ? "h-11 bg-accent-soft"
                  : "h-11 bg-surface-muted"
              }
            />
          ))}
        </div>

        <p className="mt-9 max-w-[26ch] text-balance text-2xl font-medium leading-snug tracking-[-0.02em]">
          Satu tempat untuk jadwal, tugas, dan RPS.
        </p>
      </div>

      <p className="max-w-[42ch] text-xs leading-relaxed text-muted">
        Data akademik hanya bisa diakses pemilik akun. Admin mengelola akun dan
        pengumuman, bukan isi mata kuliah.
      </p>
    </aside>
  );
}
