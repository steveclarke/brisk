#[tokio::main]
async fn main() -> std::io::Result<()> {
    let pool = std::env::var("DB_POOL").ok().and_then(|n| n.parse().ok()).unwrap_or(50);
    let db = brisk::sqlite::connect(pool).await;
    members_sqlite::migrate(&db).await;
    let port = std::env::var("RUST_PORT").unwrap_or_else(|_| "4567".into());
    members_sqlite::app(db).serve(&format!("127.0.0.1:{port}")).await
}
