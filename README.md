# brisk

A small Rust web framework built for agents to write in: Sinatra's size, with fixed conventions,
types at the edge, and raw SQL in transaction scripts that the compiler checks against the
database. The repo also holds a members-and-dues app on brisk and the same app in Sinatra, so
the two can be compared. How to write and run apps: `AGENTS.md`.

## Results (2026-12-02)

The same members API four ways: brisk on Postgres or SQLite, Sinatra, and Rails 8.1 with Active
Record. Apple M4, 10 cores, everything on one machine; oha with 64 connections, 15 seconds per
scenario, median of 3 rounds; every app holds 50 database connections, and the Ruby apps run 10
Puma workers with YJIT. Full tables, with latency and ranges: `bench/results/`.

Requests per second on **SQLite**, where nothing sits between app and database:

| Scenario | brisk | Sinatra | Rails | brisk vs Rails |
|---|---:|---:|---:|---:|
| `GET /hello` (no database) | 112,280 | 36,329 | 18,232 | 6.2x |
| `GET /members/:id` (one row) | 91,405 | 31,873 | 13,069 | 7.0x |
| `GET /members?limit=20` | 63,541 | 26,433 | 9,031 | 7.0x |
| `POST /members/:id/payments` | 10,123 | 8,007 | 2,302 | 4.4x |

On **Postgres in Docker Desktop**, the trip to the database caps all three: brisk is 1.2 to 1.3x
Sinatra and 2.6 to 3.5x Rails there. Peak memory: brisk 12 MB (64 MB with 50 SQLite connections),
Sinatra about 460 MB, Rails about 1,160 MB.

What the runs found:

- Framework speed shows only where the app is not waiting. On Postgres through Docker, one-row
  reads were 1.3x Sinatra; on SQLite, 2.9x.
- Rails' payment does two reads, a row lock and two writes (`find`, then `with_lock`), the usual
  Active Record way; brisk and Sinatra do one `update ... returning` and one insert.
- Three framework defaults were costing brisk: sqlx pinging each connection on checkout (an
  extra round trip per request), SQLite's global memory-statistics mutex (lists of 20 rows ran
  at half Sinatra's speed until `SQLITE_DEFAULT_MEMSTATUS=0` in `.cargo/config.toml`), and
  deferred SQLite transactions (payments now `BEGIN IMMEDIATE`, as Rails 8 does).

Open:

- About 1 in 10,000 brisk payments on SQLite fails with `database is locked` (39 in 3 rounds),
  and the SQLite test suite failed once in six runs, probably the same error. The Ruby apps had
  none. Opening every connection at startup did not help; the cause is not yet known.
- Postgres running natively, without Docker Desktop's VM, has not been tried.
- oha runs on the same 10 cores as the apps, which likely caps brisk's no-database figure.
