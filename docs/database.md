# Skema Database

**Status:** Terpasang — `0002_announcements.sql` dan `0003_academic.sql` sudah dibuat dan diterapkan ke PostgreSQL lokal dan Supabase Cloud (Singapore, Postgres 17.12) pada 2 Desember 2026. Uji constraint dan RLS lolos di kedua lingkungan.
**Tanggal:** 1 Desember 2026 (revisi 2 Desember 2026)
**Rujukan:** `docs/prd.md` §9, `docs/architecture.md`, `docs/decisions.md`, `docs/api.md`.

Dokumen ini merangkum keputusan skema hasil sesi perencanaan, termasuk SQL siap pakai untuk migrasi `0002_announcements.sql` dan `0003_academic.sql`. Sumber kebenaran skema tetap migrasi `sqlx` di `backend/migrations/`; dokumen ini menjelaskan alasannya.

---

## 1. Keputusan yang sudah dikunci

| # | Keputusan | Alasan / konsekuensi |
|---|-----------|----------------------|
| 1 | RPS **1:1 dengan mata kuliah** (`syllabi.course_id unique`) | Satu RPS per course per semester. Tidak ada `version`/`is_current`. Naik ke versi nanti bersifat aditif. |
| 2 | Deadline: **tanggal wajib, jam opsional** (`due_date date not null`, `due_time time null`) | Tanpa jam = jatuh tempo 23:59 waktu lokal pengguna. Sumber kebenaran waktu lokal; UTC diturunkan. |
| 3 | Status tugas: **4 nilai tersimpan** — `belum_mulai`, `dikerjakan`, `siap`, `dikumpulkan` | `terlewat` **turunan**, bukan nilai kolom. Filter API `?status=terlewat` diterjemahkan ke kondisi query. |
| 4 | **Tidak ada riwayat status** tugas | Cukup `status_changed_at`; riwayat penuh ditunda sampai ada kebutuhan nyata. |
| 5 | Pengumpulan tugas: **hanya timestamp** | `completed_at` diisi saat status `dikumpulkan`; tidak ada tautan bukti khusus. |
| 6 | Perubahan jadwal: **satu tanggal** (`effective_date date`) | Satu record = satu pertemuan. Koreksi dan pembatalan = record baru (append-only). |

### Aturan turunan (dihitung, bukan disimpan)

1. **Terlewat** = `status <> 'dikumpulkan' and due_date < hari ini (zona user)`. Perbandingan memakai `users.timezone`, bukan `current_date` server (UTC).
2. **`completed_at` invariant** = `check ((status = 'dikumpulkan') = (completed_at is not null))`. Kembali ke status lain wajib mengosongkan kolom.
3. **Perubahan jadwal aktif** = record terbaru (by `created_at`) per `(class_schedule_id, effective_date)` yang tidak direvert record lain (`reverts_change_id`).

---

## 2. Daftar tabel final (16 tabel)

### Auth & admin — sudah ada di `0001_init.sql` (5)

`users` · `sessions` · `workspaces` · `workspace_memberships` (kosong di MVP) · `audit_logs`

### Broadcast — `0002` (2)

| Tabel | Kolom kunci |
|-------|-------------|
| `announcements` | `author_id`, `title`, `body`, `severity ('info','important')`, `audience ('all')`, `is_active`, `published_at`, `expires_at`, timestamps |
| `announcement_reads` | `announcement_id`, `user_id`, `read_at` — PK gabungan, idempoten |

### Akademik — `0003` (9)

| Tabel | Kolom kunci |
|-------|-------------|
| `courses` | `name`, `code`, `semester`, `color`, `status ('active','archived')`, `archived_at`, timestamps |
| `class_schedules` | `course_id`, `day_of_week 1–7` (ISO), `starts_at time`, `ends_at time`, `timezone` (IANA), `room`, `meeting_url` |
| `schedule_changes` | `course_id`, `class_schedule_id`, `kind`, `effective_date`, snapshot `previous_*`/`new_*`, `timezone`, `reason`, `reverts_change_id`, `created_by` |
| `assignments` | `course_id`, `title`, `description`, `due_date not null`, `due_time null`, `status 4 nilai`, `priority`, `status_changed_at`, `completed_at`, `archived_at` |
| `drive_resources` | `course_id` / `assignment_id` (tepat satu), `provider`, `resource_kind`, `external_id`, `url`, `label` |
| `syllabi` | `course_id unique`, `document_url`, `notes` |
| `learning_outcomes` | `syllabus_id`, `code`, `description`, `position` |
| `syllabus_topics` | `syllabus_id`, `title`, `description`, `position`, `target_week`, `progress_status` |
| `topic_learning_outcomes` | join `syllabus_id` + `topic_id` + `learning_outcome_id` |

### Yang sengaja dipangkas

- `syllabi.version` / `is_current`
- `assignment_status_events`
- `submitted_url` / `submitted_note`
- `drive_resources.access_status` / `last_checked_at` (baru berguna bila API Drive masuk scope; D-010 hanya tautan)
- `reminders` / outbox (menunggu keputusan kanal pengingat)

---

## 3. Prinsip skema

1. Semua tabel akademik membawa `workspace_id`.
2. Setiap induk punya `unique (id, workspace_id)`; anak memakai FK komposit `(parent_id, workspace_id)` — isolasi tenant ditegakkan DB, bukan hanya filter di kode.
3. `uuid` + `gen_random_uuid()` untuk PK; `bigserial` hanya untuk log.
4. `text` + `check` untuk status (bukan enum PostgreSQL).
5. Waktu: `timestamptz` untuk instan; `date`/`time` + IANA untuk jadwal berulang dan deadline.
6. RLS deny-all + revoke role `anon`/`authenticated` di setiap migrasi baru.
7. Tidak ada unique pada `position` (reorder akan bentrok); urutan dibaca `order by position, id`.

---

## 4. `backend/migrations/0002_announcements.sql`

```sql
-- 0002: broadcast pengumuman global.
--
-- Satu baris announcements untuk semua pengguna; status baca per pengguna di
-- announcement_reads. Tidak ada fan-out per pengguna (aturan 24).

create or replace function set_updated_at()
returns trigger
language plpgsql
as $$
begin
    new.updated_at = now();
    return new;
end;
$$;

create table announcements (
    id           uuid primary key default gen_random_uuid(),
    author_id    uuid references users (id) on delete set null,
    title        text not null check (length(btrim(title)) between 1 and 200),
    body         text not null check (length(btrim(body)) between 1 and 20000),
    severity     text not null default 'info'
                     check (severity in ('info', 'important')),
    audience     text not null default 'all'
                     check (audience = 'all'),
    is_active    boolean not null default true,
    published_at timestamptz not null default now(),
    expires_at   timestamptz,
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    check (expires_at is null or expires_at > published_at)
);

create index announcements_active_idx
    on announcements (published_at desc)
    where is_active;

create trigger announcements_set_updated_at
    before update on announcements
    for each row execute function set_updated_at();

create table announcement_reads (
    announcement_id uuid not null references announcements (id) on delete cascade,
    user_id         uuid not null references users (id) on delete cascade,
    read_at         timestamptz not null default now(),
    primary key (announcement_id, user_id)
);

create index announcement_reads_user_idx
    on announcement_reads (user_id, read_at desc);

alter table announcements enable row level security;
alter table announcement_reads enable row level security;

do $$
declare
    role_name text;
begin
    foreach role_name in array array['anon', 'authenticated'] loop
        if exists (select 1 from pg_roles where rolname = role_name) then
            execute format('revoke all on table announcements from %I', role_name);
            execute format('revoke all on table announcement_reads from %I', role_name);
        end if;
    end loop;
end
$$;
```

---

## 5. `backend/migrations/0003_academic.sql`

```sql
-- 0003: inti akademik.
--
-- Semua tabel membawa workspace_id. Kepemilikan anak terhadap induk ditegakkan
-- lewat FK komposit (id, workspace_id) sehingga baris tidak bisa menunjuk data
-- milik workspace lain, bahkan bila kode lupa memfilter.

-- ---------------------------------------------------------------- courses

create table courses (
    id           uuid primary key default gen_random_uuid(),
    workspace_id uuid not null references workspaces (id) on delete cascade,
    name         text not null check (length(btrim(name)) between 1 and 200),
    code         text check (code is null or length(btrim(code)) between 1 and 40),
    semester     text check (semester is null or length(btrim(semester)) between 1 and 40),
    color        text check (color is null or color ~ '^#[0-9a-fA-F]{6}$'),
    status       text not null default 'active'
                     check (status in ('active', 'archived')),
    archived_at  timestamptz,
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    unique (id, workspace_id),
    check ((status = 'archived') = (archived_at is not null))
);

create index courses_workspace_status_idx
    on courses (workspace_id, status, name);

-- -------------------------------------------------------- class_schedules

create table class_schedules (
    id           uuid primary key default gen_random_uuid(),
    workspace_id uuid not null references workspaces (id) on delete cascade,
    course_id    uuid not null,
    day_of_week  smallint not null check (day_of_week between 1 and 7), -- ISO: 1 = Senin
    starts_at    time not null,
    ends_at      time not null,
    timezone     text not null,                     -- IANA, divalidasi di Rust
    room         text,
    meeting_url  text,
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    unique (id, workspace_id),
    foreign key (course_id, workspace_id)
        references courses (id, workspace_id) on delete cascade,
    check (ends_at > starts_at)
);

create index class_schedules_workspace_day_idx
    on class_schedules (workspace_id, day_of_week, starts_at);

-- -------------------------------------------------------- schedule_changes
-- Append-only (aturan 21): koreksi dan pembatalan selalu record baru.

create table schedule_changes (
    id                 uuid primary key default gen_random_uuid(),
    workspace_id       uuid not null references workspaces (id) on delete cascade,
    course_id          uuid not null,
    class_schedule_id  uuid,
    kind               text not null
                           check (kind in ('reschedule', 'cancellation', 'extra_session')),
    effective_date     date not null,
    previous_starts_at time,
    previous_ends_at   time,
    previous_room      text,
    new_starts_at      time,
    new_ends_at        time,
    new_room           text,
    timezone           text not null,               -- snapshot IANA saat dibuat
    reason             text,
    reverts_change_id  uuid,
    created_by         uuid references users (id) on delete set null,
    created_at         timestamptz not null default now(),
    unique (id, workspace_id),
    foreign key (course_id, workspace_id)
        references courses (id, workspace_id) on delete cascade,
    foreign key (class_schedule_id, workspace_id)
        references class_schedules (id, workspace_id) on delete cascade,
    foreign key (reverts_change_id, workspace_id)
        references schedule_changes (id, workspace_id),
    check (class_schedule_id is not null or kind = 'extra_session'),
    check (kind <> 'cancellation'
           or (new_starts_at is null and new_ends_at is null and new_room is null)),
    check (new_starts_at is null or new_ends_at is null or new_ends_at > new_starts_at)
);

create index schedule_changes_history_idx
    on schedule_changes (workspace_id, course_id, effective_date desc, created_at desc);

create index schedule_changes_upcoming_idx
    on schedule_changes (workspace_id, effective_date);

create or replace function schedule_changes_reject_update()
returns trigger
language plpgsql
as $$
begin
    raise exception 'schedule_changes bersifat append-only';
    return new;
end;
$$;

create trigger schedule_changes_no_update
    before update on schedule_changes
    for each row execute function schedule_changes_reject_update();

-- ------------------------------------------------------------ assignments

create table assignments (
    id                uuid primary key default gen_random_uuid(),
    workspace_id      uuid not null references workspaces (id) on delete cascade,
    course_id         uuid not null,
    title             text not null check (length(btrim(title)) between 1 and 200),
    description       text,
    due_date          date not null,
    due_time          time,                         -- null = 23:59 waktu lokal pengguna
    status            text not null default 'belum_mulai'
                          check (status in ('belum_mulai', 'dikerjakan', 'siap', 'dikumpulkan')),
    priority          smallint check (priority between 1 and 3),
    status_changed_at timestamptz not null default now(),
    completed_at      timestamptz,
    archived_at       timestamptz,
    created_at        timestamptz not null default now(),
    updated_at        timestamptz not null default now(),
    unique (id, workspace_id),
    foreign key (course_id, workspace_id)
        references courses (id, workspace_id) on delete cascade,
    check ((status = 'dikumpulkan') = (completed_at is not null))
);

create index assignments_due_idx
    on assignments (workspace_id, due_date)
    where status <> 'dikumpulkan' and archived_at is null;

create index assignments_course_status_idx
    on assignments (workspace_id, course_id, status);

-- -------------------------------------------------------- drive_resources

create table drive_resources (
    id            uuid primary key default gen_random_uuid(),
    workspace_id  uuid not null references workspaces (id) on delete cascade,
    course_id     uuid,
    assignment_id uuid,
    provider      text not null default 'google_drive'
                      check (provider in ('google_drive', 'other')),
    resource_kind text not null default 'folder'
                      check (resource_kind in ('file', 'folder', 'other')),
    external_id   text,
    url           text not null check (length(url) between 1 and 2048),
    label         text,
    created_at    timestamptz not null default now(),
    updated_at    timestamptz not null default now(),
    unique (id, workspace_id),
    foreign key (course_id, workspace_id)
        references courses (id, workspace_id) on delete cascade,
    foreign key (assignment_id, workspace_id)
        references assignments (id, workspace_id) on delete cascade,
    check (num_nonnulls(course_id, assignment_id) = 1)
);

create index drive_resources_course_idx
    on drive_resources (workspace_id, course_id);

create index drive_resources_assignment_idx
    on drive_resources (workspace_id, assignment_id);

-- ------------------------------------------------------------ RPS / CPMK

create table syllabi (
    id           uuid primary key default gen_random_uuid(),
    workspace_id uuid not null references workspaces (id) on delete cascade,
    course_id    uuid not null unique,               -- 1 RPS per mata kuliah
    document_url text check (document_url is null or length(document_url) <= 2048),
    notes        text,
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    unique (id, workspace_id),
    foreign key (course_id, workspace_id)
        references courses (id, workspace_id) on delete cascade
);

create table learning_outcomes (
    id           uuid primary key default gen_random_uuid(),
    workspace_id uuid not null references workspaces (id) on delete cascade,
    syllabus_id  uuid not null,
    code         text not null check (length(btrim(code)) between 1 and 32),
    description  text not null check (length(btrim(description)) between 1 and 2000),
    position     integer not null default 0 check (position >= 0),
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    unique (id, workspace_id),
    unique (syllabus_id, id),
    unique (syllabus_id, code),
    foreign key (syllabus_id, workspace_id)
        references syllabi (id, workspace_id) on delete cascade
);

create index learning_outcomes_order_idx
    on learning_outcomes (syllabus_id, position, id);

create table syllabus_topics (
    id              uuid primary key default gen_random_uuid(),
    workspace_id    uuid not null references workspaces (id) on delete cascade,
    syllabus_id     uuid not null,
    title           text not null check (length(btrim(title)) between 1 and 200),
    description     text,
    position        integer not null default 0 check (position >= 0),
    target_week     smallint check (target_week between 1 and 20),
    progress_status text not null default 'not_started'
                        check (progress_status in ('not_started', 'in_progress', 'done')),
    created_at      timestamptz not null default now(),
    updated_at      timestamptz not null default now(),
    unique (id, workspace_id),
    unique (syllabus_id, id),
    foreign key (syllabus_id, workspace_id)
        references syllabi (id, workspace_id) on delete cascade
);

create index syllabus_topics_order_idx
    on syllabus_topics (syllabus_id, position, id);

create table topic_learning_outcomes (
    syllabus_id         uuid not null,
    topic_id            uuid not null,
    learning_outcome_id uuid not null,
    created_at          timestamptz not null default now(),
    primary key (topic_id, learning_outcome_id),
    foreign key (syllabus_id, topic_id)
        references syllabus_topics (syllabus_id, id) on delete cascade,
    foreign key (syllabus_id, learning_outcome_id)
        references learning_outcomes (syllabus_id, id) on delete cascade
);

-- ------------------------------------------------------- updated_at trigger

do $$
declare
    tbl text;
begin
    foreach tbl in array array[
        'courses', 'class_schedules', 'assignments', 'drive_resources',
        'syllabi', 'learning_outcomes', 'syllabus_topics'
    ] loop
        execute format(
            'create trigger %I before update on %I for each row execute function set_updated_at()',
            tbl || '_set_updated_at', tbl
        );
    end loop;
end
$$;

-- ------------------------------------------------------------ RLS deny-all

alter table courses enable row level security;
alter table class_schedules enable row level security;
alter table schedule_changes enable row level security;
alter table assignments enable row level security;
alter table drive_resources enable row level security;
alter table syllabi enable row level security;
alter table learning_outcomes enable row level security;
alter table syllabus_topics enable row level security;
alter table topic_learning_outcomes enable row level security;

do $$
declare
    role_name text;
begin
    foreach role_name in array array['anon', 'authenticated'] loop
        if exists (select 1 from pg_roles where rolname = role_name) then
            execute format('revoke all on table courses from %I', role_name);
            execute format('revoke all on table class_schedules from %I', role_name);
            execute format('revoke all on table schedule_changes from %I', role_name);
            execute format('revoke all on table assignments from %I', role_name);
            execute format('revoke all on table drive_resources from %I', role_name);
            execute format('revoke all on table syllabi from %I', role_name);
            execute format('revoke all on table learning_outcomes from %I', role_name);
            execute format('revoke all on table syllabus_topics from %I', role_name);
            execute format('revoke all on table topic_learning_outcomes from %I', role_name);
        end if;
    end loop;
end
$$;
```

---

## 6. Dokumen yang harus ikut diperbarui saat implementasi

Sudah diperbarui 2 Desember 2026:

| File | Perubahan |
|------|-----------|
| `docs/decisions.md` | D-011 s.d. D-016: RPS 1:1, deadline tanggal + jam opsional, 4 status + `terlewat` turunan, tanpa riwayat status tugas, pengumpulan hanya timestamp, perubahan jadwal satu tanggal. |
| `docs/api.md` | `terlewat` ditandai nilai turunan; RPS tanpa versi. |
| `docs/prd.md` | §9 tanpa "versinya"; §13 edge case RPS; §17 pertanyaan 6 dan 8 terjawab. |
| `docs/architecture.md` | Daftar 11 tabel baru + invariant database + development memakai Postgres lokal. |
| `docs/progress.md` | Migrasi 0002/0003 tercatat selesai dan terverifikasi. |

---

## 7. Verifikasi setelah dibuat

```bash
cd backend
sqlx migrate run          # butuh DATABASE_URL yang hidup
sqlx migrate info
```

Hasil 2 Desember 2026: ketiga migrasi terpasang di database lokal `akademik_dev`; 16 tabel aplikasi + `_sqlx_migrations`.

Uji invariant dapat diulang kapan saja (transaksi di-ROLLBACK, aman untuk database dev berisi data):

```bash
cd backend
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f tests/schema_invariants.sql
```

Cakupan: FK komposit lintas workspace, `completed_at` ↔ status, trigger append-only, `cancellation`, `extra_session`, `audience`, idempotensi baca pengumuman, RPS unik, `drive_resources`, `archived_at`, dan trigger `updated_at`. Semua lolos.

Uji isolasi tenant minimal:

1. Buat workspace A dan B.
2. Insert `courses` di workspace B.
3. Insert `assignments` dengan `workspace_id = A` tetapi `course_id` milik B.
4. Harapan: ditolak oleh FK komposit, bukan oleh kode aplikasi.

Uji invariant lain:

- `assignments` dengan `status='dikumpulkan'` dan `completed_at` null → ditolak CHECK.
- `UPDATE schedule_changes SET reason = ...` → ditolak trigger append-only.
- `INSERT announcements` dengan `audience='class'` → ditolak CHECK.

---

## 8. Sisa yang masih terbuka (tidak memblokir `0003`)

| Topik | Dampak |
|-------|--------|
| Kanal pengingat (in-app saja atau eksternal) | Menentukan isi `0004_reminders.sql` dan apakah perlu outbox + idempotency key. |
| Kebijakan retensi/ekspor data | Menentukan hard delete vs arsip permanen; sementara: course diarsipkan, assignment/tautan dihapus dengan konfirmasi, pengumuman hanya dinonaktifkan. |
| Apakah admin boleh membaca data akademik user lain | Kebijakan, tanpa perubahan kolom. |
| Target RPO/RTO dan prosedur restore | Operasional, bukan skema. |
