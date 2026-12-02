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
