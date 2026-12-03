//! The members-and-dues API on brisk and SQLite: the same routes and handlers as members-rust. The route table below is the whole app at a glance.

mod home;
mod members;
mod payments;

use brisk::sqlite::{App, Db};

pub fn app(db: Db) -> App {
    App::new(db)
        .get("/", home::show)
        .get("/hello", home::hello)
        .get("/members", members::index)
        .post("/members", members::create)
        .get("/members/:id", members::show)
        .post("/members/:id/payments", payments::create)
}

/// Runs the SQL files in `migrations/`, which are compiled into the binary.
pub async fn migrate(db: &Db) {
    sqlx::migrate!("./migrations")
        .run(db)
        .await
        .unwrap_or_else(|e| panic!("migrations failed: {e}"));
}
