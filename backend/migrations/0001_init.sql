-- Skema awal Academic Hub.
--
-- Cakupan: akun, sesi, workspace, membership (future), audit.
-- Semua tabel akademik nanti membawa workspace_id dan tidak menambah jalur
-- akses selain lewat backend.

create extension if not exists citext;

create table users (
    id                      uuid primary key default gen_random_uuid(),
    email                   citext not null unique,
    password_hash           text not null,
    role                    text not null default 'user'
                                check (role in ('admin', 'user')),
    status                  text not null default 'active'
                                check (status in ('active', 'disabled')),
    timezone                text not null default 'Asia/Jakarta',
    must_change_password    boolean not null default false,
    temp_password_expires_at timestamptz,
    failed_attempts         integer not null default 0,
    locked_until            timestamptz,
    password_changed_at     timestamptz not null default now(),
    created_at              timestamptz not null default now(),
    updated_at              timestamptz not null default now()
);

comment on column users.password_hash is 'PHC string Argon2id; tidak pernah dikirim ke klien.';

create table sessions (
    id            uuid primary key default gen_random_uuid(),
    user_id       uuid not null references users (id) on delete cascade,
    token_hash    bytea not null unique,
    scope         text not null default 'full'
                      check (scope in ('full', 'password_change')),
    user_agent    text,
    ip            inet,
    created_at    timestamptz not null default now(),
    last_seen_at  timestamptz not null default now(),
    expires_at    timestamptz not null,
    revoked_at    timestamptz
);

create index sessions_user_id_idx on sessions (user_id);
create index sessions_expires_at_idx on sessions (expires_at);

create table workspaces (
    id          uuid primary key default gen_random_uuid(),
    owner_id    uuid not null references users (id) on delete cascade,
    kind        text not null default 'personal'
                    check (kind in ('personal', 'class')),
    name        text not null default 'Personal',
    created_at  timestamptz not null default now()
);

create unique index workspaces_one_personal_per_owner_idx
    on workspaces (owner_id)
    where kind = 'personal';

create table workspace_memberships (
    workspace_id  uuid not null references workspaces (id) on delete cascade,
    user_id       uuid not null references users (id) on delete cascade,
    role          text not null default 'viewer'
                      check (role in ('owner', 'admin', 'editor', 'viewer')),
    status        text not null default 'active'
                      check (status in ('invited', 'active', 'removed')),
    created_at    timestamptz not null default now(),
    primary key (workspace_id, user_id)
);

create table audit_logs (
    id           bigserial primary key,
    actor_id     uuid references users (id) on delete set null,
    action       text not null,
    target_type  text,
    target_id    uuid,
    metadata     jsonb not null default '{}'::jsonb,
    created_at   timestamptz not null default now()
);

create index audit_logs_actor_created_idx on audit_logs (actor_id, created_at desc);

-- RLS deny-all: hanya backend (pemilik skema) yang boleh mengakses.
-- RLS di sini lapisan tambahan, bukan mekanisme otorisasi aplikasi.
alter table users enable row level security;
alter table sessions enable row level security;
alter table workspaces enable row level security;
alter table workspace_memberships enable row level security;
alter table audit_logs enable row level security;

-- Cabut akses role Supabase bila ada. Dibungkus supaya migrasi tetap jalan pada
-- Postgres lokal yang tidak punya role anon/authenticated.
do $$
declare
    role_name text;
begin
    foreach role_name in array array['anon', 'authenticated'] loop
        if exists (select 1 from pg_roles where rolname = role_name) then
            execute format('revoke all on all tables in schema public from %I', role_name);
            execute format('revoke all on all sequences in schema public from %I', role_name);
            execute format(
                'alter default privileges in schema public revoke all on tables from %I',
                role_name
            );
            execute format(
                'alter default privileges in schema public revoke all on sequences from %I',
                role_name
            );
        end if;
    end loop;
end
$$;
