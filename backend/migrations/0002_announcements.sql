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
