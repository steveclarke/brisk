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

pub use sqlx::{Postgres, Sqlite};

/// The app's database pool, shared by all handlers. Postgres unless the app uses
/// `brisk::sqlite`.
pub type Db<D = Postgres> = sqlx::Pool<D>;

/// What every handler returns. `Result` alone means `Result<Response, Error>`.
pub type Result<T = Response> = std::result::Result<T, Error>;

/// Connects to Postgres at `DATABASE_URL` with a pool of `max_connections`.
pub async fn connect(max_connections: u32) -> Db {
    let url = std::env::var("DATABASE_URL").expect("brisk: DATABASE_URL is not set");
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(max_connections)
        // sqlx pings each connection on checkout by default: an extra round trip per request.
        // A broken connection still fails the query and is replaced.
        .test_before_acquire(false)
        .connect(&url)
        .await
        .unwrap_or_else(|e| panic!("brisk: cannot connect to Postgres: {e}"))
}

/// The same framework on SQLite: an app imports `App`, `Cx`, `Db` and `connect` from here
/// instead of the crate root, and everything else is unchanged.
pub mod sqlite {
    use std::str::FromStr;
    use std::time::Duration;

    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

    pub type App = crate::App<sqlx::Sqlite>;
    pub type Cx = crate::Cx<sqlx::Sqlite>;
    pub type Db = crate::Db<sqlx::Sqlite>;
    pub type TestClient = crate::TestClient<sqlx::Sqlite>;

    /// Opens the SQLite file at `DATABASE_URL` (`sqlite:path`) with a pool of
    /// `max_connections`, in WAL mode so reads never wait on the one writer.
    pub async fn connect(max_connections: u32) -> Db {
        let url = std::env::var("DATABASE_URL").expect("brisk: DATABASE_URL is not set");
        let options = SqliteConnectOptions::from_str(&url)
            .unwrap_or_else(|e| panic!("brisk: bad SQLite URL {url:?}: {e}"))
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .busy_timeout(Duration::from_secs(5))
            .foreign_keys(true);
        SqlitePoolOptions::new()
            .max_connections(max_connections)
            .test_before_acquire(false)
            .connect_with(options)
            .await
            .unwrap_or_else(|e| panic!("brisk: cannot open SQLite: {e}"))
    }
}
