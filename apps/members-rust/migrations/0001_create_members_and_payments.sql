create table members (
  id bigserial primary key,
  name text not null,
  email text not null unique,
  balance_cents bigint not null default 0,
  created_at timestamptz not null default now()
);

create table payments (
  id bigserial primary key,
  member_id bigint not null references members (id),
  amount_cents bigint not null check (amount_cents > 0),
  created_at timestamptz not null default now()
);

create index payments_member_id on payments (member_id);
