-- The SQLite version of seed.sql: 10,000 members, no payments.
.timeout 5000
delete from payments;
delete from members;
with recursive n(i) as (select 1 union all select i + 1 from n where i < 10000)
insert into members (name, email)
select 'Member ' || i, 'member' || i || '@example.com' from n;
