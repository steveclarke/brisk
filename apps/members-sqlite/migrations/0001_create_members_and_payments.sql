create table members (
  id integer primary key not null,
  name text not null,
  email text not null unique,
  balance_cents integer not null default 0,
  created_at text not null default (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);

create table payments (
  id integer primary key not null,
  member_id integer not null references members (id),
  amount_cents integer not null check (amount_cents > 0),
  created_at text not null default (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);

create index payments_member_id on payments (member_id);
