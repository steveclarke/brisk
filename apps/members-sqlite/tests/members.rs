//! Runs against the database at DATABASE_URL, through `app.test()`: no server, no network.

use brisk::sqlite::TestClient;
use brisk::{StatusCode, json};

async fn client() -> TestClient {
    let db = brisk::sqlite::connect(5).await;
    members_sqlite::migrate(&db).await;
    members_sqlite::app(db).test()
}

fn unique_email() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    format!("test-{}@example.com", nanos.as_nanos())
}

#[tokio::test]
async fn creates_a_member_and_reads_it_back() {
    let app = client().await;
    let email = unique_email();

    let created = app.post("/members", json!({ "name": " Ada ", "email": email.to_uppercase() })).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let member = created.json_body();
    assert_eq!(member["name"], "Ada");
    assert_eq!(member["email"], email);

    let shown = app.get(&format!("/members/{}", member["id"])).await;
    assert_eq!(shown.status(), StatusCode::OK);
    assert_eq!(shown.json_body()["email"], email);
}

#[tokio::test]
async fn refuses_bad_input_before_touching_the_database() {
    let app = client().await;
    let bad_email = app.post("/members", json!({ "name": "Ada", "email": "nope" })).await;
    assert_eq!(bad_email.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let missing_name = app.post("/members", json!({ "email": unique_email() })).await;
    assert_eq!(missing_name.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let bad_id = app.get("/members/abc").await;
    assert_eq!(bad_id.status(), StatusCode::BAD_REQUEST);

    let bad_limit = app.get("/members?limit=0").await;
    assert_eq!(bad_limit.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_taken_email_is_a_conflict() {
    let app = client().await;
    let email = unique_email();
    app.post("/members", json!({ "name": "Ada", "email": email })).await;
    let again = app.post("/members", json!({ "name": "Ada", "email": email })).await;
    assert_eq!(again.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn a_payment_lowers_the_balance_in_one_transaction() {
    let app = client().await;
    let member = app.post("/members", json!({ "name": "Ada", "email": unique_email() })).await;
    let id = member.json_body()["id"].clone();

    let paid = app.post(&format!("/members/{id}/payments"), json!({ "amount_cents": 2500 })).await;
    assert_eq!(paid.status(), StatusCode::CREATED);
    assert_eq!(paid.json_body()["balance_cents"], -2500);

    let refused = app.post(&format!("/members/{id}/payments"), json!({ "amount_cents": 0 })).await;
    assert_eq!(refused.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let shown = app.get(&format!("/members/{id}")).await;
    assert_eq!(shown.json_body()["balance_cents"], -2500);
}

#[tokio::test]
async fn a_payment_for_a_missing_member_is_404() {
    let app = client().await;
    let response = app.post("/members/0/payments", json!({ "amount_cents": 100 })).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_routes_and_methods() {
    let app = client().await;
    assert_eq!(app.get("/nope").await.status(), StatusCode::NOT_FOUND);
    assert_eq!(app.delete("/members/1").await.status(), StatusCode::METHOD_NOT_ALLOWED);
}
