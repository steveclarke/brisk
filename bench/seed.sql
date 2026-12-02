-- Resets both apps' shared data to the same starting point: 10,000 members, no payments.
truncate payments, members restart identity;
insert into members (name, email)
select 'Member ' || n, 'member' || n || '@example.com'
from generate_series(1, 10000) as n;
