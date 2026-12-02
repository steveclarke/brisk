//! brisk: a small web framework built for agents to write in.
//!
//! Four rules, each there to make an agent's mistakes show up early:
//!
//! 1. One handler shape: `async fn(Cx) -> Result`. Nothing else is accepted.
//! 2. Input becomes a type at the edge (`cx.param`, `cx.query`, `cx.json`). Bad input is
//!    rejected with 400 or 422 before the handler's own code runs.
//! 3. Errors are values. `?` turns a missing row into 404, a unique violation into 409, a check
//!    violation into 422 and anything else into a logged 500.
//! 4. Data access is raw SQL inside the handler (Fowler's Transaction Script), written with
//!    `sqlx::query!`, which checks each statement against the real schema at compile time.
//!    There is no model layer; repeating a query is fine.

mod cx;
mod error;
mod response;
mod router;
mod server;
mod testing;

pub use cx::Cx;
pub use error::Error;
pub use hyper::{Method, StatusCode};
pub use response::Response;
pub use router::App;
pub use serde_json::json;
pub use sqlx;
pub use testing::TestClient;

/// The database every brisk app uses: one Postgres pool, shared by all handlers.
pub type Db = sqlx::PgPool;

/// What every handler returns. `Result` alone means `Result<Response, Error>`.
pub type Result<T = Response> = std::result::Result<T, Error>;

/// Connects to Postgres at `DATABASE_URL` with a pool of `max_connections`.
pub async fn connect(max_connections: u32) -> Db {
    let url = std::env::var("DATABASE_URL").expect("brisk: DATABASE_URL is not set");
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(max_connections)
        .connect(&url)
        .await
        .unwrap_or_else(|e| panic!("brisk: cannot connect to Postgres: {e}"))
}
