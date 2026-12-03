use brisk::sqlite::Cx;
use brisk::{Response, Result, json};

/// GET / — a one-line HTML page with the member count.
pub async fn show(cx: Cx) -> Result {
    let count = sqlx::query_scalar!(r#"select count(*) as "count!" from members"#)
        .fetch_one(&cx.db)
        .await?;
    Ok(Response::html(format!(
        "<!doctype html><title>Members</title><h1>{count} members</h1>"
    )))
}

/// GET /hello — no database, to measure the framework alone.
pub async fn hello(_cx: Cx) -> Result {
    Ok(Response::json(&json!({ "hello": "world" })))
}
