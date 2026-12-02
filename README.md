# brisk

A small Rust web framework built for agents to write in: Sinatra's size, with fixed conventions,
types at the edge, and raw SQL in transaction scripts that the compiler checks against the
database. The repo also holds a members-and-dues app on brisk and the same app in Sinatra, so
the two can be compared. How to write and run apps: `AGENTS.md`.

## First benchmark (2026-12-02)

Apple M4, 10 cores, everything on one machine, Postgres 18 in Docker; 64 connections, 15 seconds
per scenario; both apps hold 50 database connections. Full table:
`bench/results/2026-12-02-1952.md`.

| Scenario | brisk req/s | Sinatra req/s | Speed-up |
|---|---:|---:|---:|
| `GET /hello` (no database) | 166,374 | 50,277 | 3.3x |
| `GET /members/:id` (one row) | 15,830 | 16,296 | 1.0x |
| `GET /members?limit=20` | 12,884 | 12,595 | 1.0x |
| `POST /members/:id/payments` (transaction) | 6,243 | 5,614 | 1.1x |

Memory after the run: brisk 14 MB, Sinatra (10 Puma workers) 537 MB. brisk's p99 latency is lower
in every scenario (20.9 vs 29.5 ms on payments).

Where a request touches the database, both apps run at the database's speed. Under the one-row
load, brisk used under one core of ten and Postgres about three, so the limit is the trip to
Postgres through Docker Desktop's VM, not either framework. Postgres running natively, or on
Linux, has not been tried; that is the next test.
