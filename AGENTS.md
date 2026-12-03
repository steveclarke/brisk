# brisk

brisk is a small Rust web framework built for agents to write in, plus a members-and-dues app on
it and the same app in Sinatra for comparison. It is an experiment, started 2026-12-02 after
Laravel's Rust and Go betas and DHH's post on transaction scripts; the discussion is in Hugo at
`factory/discussions/agent-native-framework.md`.

## Layout

- `brisk/`: the framework (about 530 lines). `src/lib.rs` states its four rules.
- `apps/members-rust/`: the members app on brisk. `src/lib.rs` holds the whole route table.
- `apps/members-sqlite/`: the same brisk app on SQLite (`use brisk::sqlite::Cx`).
- `apps/members-sinatra/`: the same app in Sinatra, on Postgres (`config.ru`) or SQLite
  (`config_sqlite.ru`), for the benchmark only.
- `apps/members-rails/`: the same app in Rails 8.1 with Active Record, for the benchmark only.
- `bin/check BASE_URL`: the same 16 requests against either app, each status code checked.
- `bin/bench [seconds] [connections] [rounds]`: benchmarks all three (`BACKEND=sqlite` for SQLite,
  `DB_POOL` for database connections per app); results in `bench/results/`.
- `.sqlx/`: saved query metadata, so the Rust code builds without a running database.

## Writing a brisk app

The conventions are fixed so every app, and every agent, writes each piece the same way.

- **Route table:** every route is in the app's `src/lib.rs`, in one `App::new(db)` chain.
- **One file per resource:** `src/<resource>.rs` (plural, `members.rs`), holding that resource's
  handlers, its output structs and its input types.
- **One handler shape:** `pub async fn <action>(cx: Cx) -> Result`, with actions named `index`,
  `show`, `create`, `update` and `destroy`. Each has a doc comment naming its route and its
  statuses.
- **Input becomes a type first:** read input only through `cx.param`, `cx.query` and `cx.json`.
  A rule about a value lives in a newtype with `#[serde(try_from = ...)]` (see `Email`, `Cents`),
  never in an `if` inside the handler. Bad input then never reaches the handler's own code.
- **Transaction scripts, raw SQL:** each handler holds its own SQL, written with `sqlx::query!`,
  `query_as!` or `query_scalar!`, which check it against the database when the code compiles.
  There is no model or repository layer; repeating a query in two handlers is expected. A handler
  that writes more than once opens `cx.transaction()` and commits at the end.
- **Errors are `?`:** a missing row is 404, a unique violation 409, a check violation 422,
  anything else a logged 500. Use `brisk::Error` variants for anything else; never build an
  error response by hand.
- **Schema changes:** a new numbered file in `migrations/`, then `sqlx migrate run --source
  apps/members-rust/migrations` and `cargo sqlx prepare --workspace`; commit `.sqlx/` with it.
- **Tests:** `tests/<resource>.rs`, through `app.test()`, against the real database.

## Running it

Ports come from Outport (`outport up` writes `.env`). Postgres runs in Docker.

```sh
docker compose up -d
set -a; . ./.env; set +a
sqlx migrate run --source apps/members-rust/migrations
cargo run --release -p members-rust          # the app, on RUST_PORT
cargo test --release -p members-rust         # needs the database
bin/check http://127.0.0.1:$RUST_PORT
bin/bench                                    # starts and stops every app itself
```

The Sinatra app runs with `bundle exec puma -C puma.rb config.ru` in `apps/members-sinatra`
(Ruby from `mise.toml`, `RUBY_YJIT_ENABLE=1` for the benchmark).
