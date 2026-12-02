-- Uji invariant skema 0002/0003.
--
-- Jalankan terhadap database dev (migrasi sudah terpasang):
--   psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f tests/schema_invariants.sql
--
-- Seluruh uji berjalan dalam satu transaksi dan di-ROLLBACK, jadi aman
-- dijalankan pada database dev yang sudah berisi data.

\set ON_ERROR_STOP on

begin;

-- Hasil SELECT dari helper tidak perlu tampil.
\o /dev/null

create function pg_temp.expect_error(stmt text, expected text)
returns void
language plpgsql
as $$
begin
    begin
        execute stmt;
    exception when others then
        if position(expected in sqlerrm) = 0 then
            raise exception 'error tidak sesuai. diharapkan "%", didapat: %', expected, sqlerrm;
        end if;
        return;
    end;
    raise exception 'statement seharusnya ditolak: %', stmt;
end;
$$;

-- ------------------------------------------------------------- fixtures

insert into users (id, email, password_hash) values
    ('00000000-0000-0000-0000-000000000001', 'inv-a@test.local', 'x'),
    ('00000000-0000-0000-0000-000000000002', 'inv-b@test.local', 'x');

insert into workspaces (id, owner_id, name) values
    ('00000000-0000-0000-0000-000000000011', '00000000-0000-0000-0000-000000000001', 'A'),
    ('00000000-0000-0000-0000-000000000012', '00000000-0000-0000-0000-000000000002', 'B');

insert into courses (id, workspace_id, name) values
    ('00000000-0000-0000-0000-000000000101', '00000000-0000-0000-0000-000000000012', 'Kursus B');

-- ------------------------------------------------- isolasi tenant (FK)

select pg_temp.expect_error(
    $sql$ insert into assignments (workspace_id, course_id, title, due_date)
          values ('00000000-0000-0000-0000-000000000011',
                  '00000000-0000-0000-0000-000000000101',
                  'Bocor', '2026-12-10') $sql$,
    'violates foreign key constraint'
);

insert into assignments (id, workspace_id, course_id, title, due_date) values
    ('00000000-0000-0000-0000-000000000301',
     '00000000-0000-0000-0000-000000000012',
     '00000000-0000-0000-0000-000000000101',
     'Sah', '2026-12-10');

-- ------------------------------------------------- completed_at invariant

select pg_temp.expect_error(
    $sql$ insert into assignments (workspace_id, course_id, title, due_date, status)
          values ('00000000-0000-0000-0000-000000000012',
                  '00000000-0000-0000-0000-000000000101',
                  'X', '2026-12-11', 'dikumpulkan') $sql$,
    'violates check constraint'
);

select pg_temp.expect_error(
    $sql$ insert into assignments (workspace_id, course_id, title, due_date, completed_at)
          values ('00000000-0000-0000-0000-000000000012',
                  '00000000-0000-0000-0000-000000000101',
                  'X', '2026-12-11', now()) $sql$,
    'violates check constraint'
);

insert into assignments (workspace_id, course_id, title, due_date, status, completed_at) values
    ('00000000-0000-0000-0000-000000000012',
     '00000000-0000-0000-0000-000000000101',
     'Y', '2026-12-11', 'dikumpulkan', now());

-- ------------------------------------------- schedule_changes append-only

insert into class_schedules (id, workspace_id, course_id, day_of_week, starts_at, ends_at, timezone) values
    ('00000000-0000-0000-0000-000000000201',
     '00000000-0000-0000-0000-000000000012',
     '00000000-0000-0000-0000-000000000101',
     1, '08:00', '09:40', 'Asia/Jakarta');

insert into schedule_changes (workspace_id, course_id, class_schedule_id, kind, effective_date, new_starts_at, new_ends_at, timezone) values
    ('00000000-0000-0000-0000-000000000012',
     '00000000-0000-0000-0000-000000000101',
     '00000000-0000-0000-0000-000000000201',
     'reschedule', '2026-12-08', '10:00', '11:40', 'Asia/Jakarta');

select pg_temp.expect_error(
    $sql$ update schedule_changes set reason = 'ubah' $sql$,
    'append-only'
);

insert into schedule_changes (workspace_id, course_id, class_schedule_id, kind, effective_date, timezone) values
    ('00000000-0000-0000-0000-000000000012',
     '00000000-0000-0000-0000-000000000101',
     '00000000-0000-0000-0000-000000000201',
     'cancellation', '2026-12-08', 'Asia/Jakarta');

select pg_temp.expect_error(
    $sql$ insert into schedule_changes (workspace_id, course_id, class_schedule_id, kind, effective_date, new_starts_at, new_ends_at, timezone)
          values ('00000000-0000-0000-0000-000000000012',
                  '00000000-0000-0000-0000-000000000101',
                  '00000000-0000-0000-0000-000000000201',
                  'cancellation', '2026-12-09', '10:00', '11:00', 'Asia/Jakarta') $sql$,
    'violates check constraint'
);

select pg_temp.expect_error(
    $sql$ insert into schedule_changes (workspace_id, course_id, kind, effective_date, timezone)
          values ('00000000-0000-0000-0000-000000000012',
                  '00000000-0000-0000-0000-000000000101',
                  'reschedule', '2026-12-10', 'Asia/Jakarta') $sql$,
    'violates check constraint'
);

insert into schedule_changes (workspace_id, course_id, kind, effective_date, new_starts_at, new_ends_at, timezone) values
    ('00000000-0000-0000-0000-000000000012',
     '00000000-0000-0000-0000-000000000101',
     'extra_session', '2026-12-10', '13:00', '14:40', 'Asia/Jakarta');

-- ------------------------------------------------------------ broadcast

select pg_temp.expect_error(
    $sql$ insert into announcements (author_id, title, body, audience)
          values ('00000000-0000-0000-0000-000000000001', 'T', 'B', 'class') $sql$,
    'violates check constraint'
);

insert into announcements (id, author_id, title, body) values
    ('00000000-0000-0000-0000-000000000401',
     '00000000-0000-0000-0000-000000000001', 'Judul', 'Isi');

insert into announcement_reads (announcement_id, user_id) values
    ('00000000-0000-0000-0000-000000000401', '00000000-0000-0000-0000-000000000002')
on conflict do nothing;

insert into announcement_reads (announcement_id, user_id) values
    ('00000000-0000-0000-0000-000000000401', '00000000-0000-0000-0000-000000000002')
on conflict do nothing;

do $$
begin
    if (select count(*) from announcement_reads
        where announcement_id = '00000000-0000-0000-0000-000000000401'
          and user_id = '00000000-0000-0000-0000-000000000002') <> 1 then
        raise exception 'announcement_reads tidak idempoten';
    end if;
end;
$$;

-- ------------------------------------------------------------- RPS / CPMK

insert into syllabi (workspace_id, course_id) values
    ('00000000-0000-0000-0000-000000000012', '00000000-0000-0000-0000-000000000101');

select pg_temp.expect_error(
    $sql$ insert into syllabi (workspace_id, course_id)
          values ('00000000-0000-0000-0000-000000000012',
                  '00000000-0000-0000-0000-000000000101') $sql$,
    'duplicate key'
);

select pg_temp.expect_error(
    $sql$ insert into learning_outcomes (workspace_id, syllabus_id, code, description)
          values ('00000000-0000-0000-0000-000000000011',
                  (select id from syllabi where course_id = '00000000-0000-0000-0000-000000000101'),
                  'CPMK1', 'x') $sql$,
    'violates foreign key constraint'
);

-- ------------------------------------------------------- drive_resources

select pg_temp.expect_error(
    $sql$ insert into drive_resources (workspace_id, url)
          values ('00000000-0000-0000-0000-000000000012', 'https://drive.example/x') $sql$,
    'violates check constraint'
);

select pg_temp.expect_error(
    $sql$ insert into drive_resources (workspace_id, course_id, assignment_id, url)
          values ('00000000-0000-0000-0000-000000000012',
                  '00000000-0000-0000-0000-000000000101',
                  '00000000-0000-0000-0000-000000000301',
                  'https://drive.example/x') $sql$,
    'violates check constraint'
);

-- --------------------------------------------- archived_at & updated_at

select pg_temp.expect_error(
    $sql$ insert into courses (workspace_id, name, status)
          values ('00000000-0000-0000-0000-000000000012', 'Arsip', 'archived') $sql$,
    'violates check constraint'
);

-- Trigger harus menimpa nilai updated_at yang dikirim klien.
update courses set name = 'Kursus B2', updated_at = timestamptz '2000-01-01'
where id = '00000000-0000-0000-0000-000000000101';

\o

do $$
begin
    if (select updated_at > timestamptz '2000-01-01' from courses
        where id = '00000000-0000-0000-0000-000000000101') is not true then
        raise exception 'trigger updated_at tidak bekerja';
    end if;
    raise notice 'Semua invariant skema lolos';
end;
$$;

rollback;
