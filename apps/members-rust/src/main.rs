#[tokio::main]
async fn main() -> std::io::Result<()> {
    let db = brisk::connect(50).await;
    members_rust::migrate(&db).await;
    let port = std::env::var("RUST_PORT").unwrap_or_else(|_| "4567".into());
    members_rust::app(db).serve(&format!("127.0.0.1:{port}")).await
}
