use brisk::{Cx, Response, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Member {
    id: i64,
    name: String,
    email: String,
    balance_cents: i64,
    created_at: String,
}

/// GET /members?limit=20 — newest members first.
pub async fn index(cx: Cx) -> Result {
    let page: Page = cx.query()?;
    let members = sqlx::query_as!(
        Member,
        r#"select id, name, email, balance_cents, created_at::text as "created_at!"
           from members order by id desc limit $1"#,
        page.limit.0
    )
    .fetch_all(&cx.db)
    .await?;
    Ok(Response::json(&members))
}

/// GET /members/:id — one member, or 404.
pub async fn show(cx: Cx) -> Result {
    let id: i64 = cx.param("id")?;
    let member = sqlx::query_as!(
        Member,
        r#"select id, name, email, balance_cents, created_at::text as "created_at!"
           from members where id = $1"#,
        id
    )
    .fetch_one(&cx.db)
    .await?;
    Ok(Response::json(&member))
}

/// POST /members {"name", "email"} — 201, 409 for a taken email, 422 for invalid input.
pub async fn create(cx: Cx) -> Result {
    let new: NewMember = cx.json()?;
    let member = sqlx::query_as!(
        Member,
        r#"insert into members (name, email) values ($1, $2)
           returning id, name, email, balance_cents, created_at::text as "created_at!""#,
        new.name.0,
        new.email.0
    )
    .fetch_one(&cx.db)
    .await?;
    Ok(Response::created(&member))
}

#[derive(Deserialize)]
pub struct Page {
    #[serde(default)]
    limit: Limit,
}

/// 1 to 100 records; 20 when not given.
#[derive(Deserialize)]
#[serde(try_from = "i64")]
pub struct Limit(i64);

impl Default for Limit {
    fn default() -> Self {
        Limit(20)
    }
}

impl TryFrom<i64> for Limit {
    type Error = String;
    fn try_from(n: i64) -> std::result::Result<Self, String> {
        match n {
            1..=100 => Ok(Limit(n)),
            _ => Err(format!("limit must be 1 to 100, got {n}")),
        }
    }
}

#[derive(Deserialize)]
pub struct NewMember {
    name: Name,
    email: Email,
}

/// A trimmed, non-empty name of at most 200 characters.
#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Name(String);

impl TryFrom<String> for Name {
    type Error = String;
    fn try_from(raw: String) -> std::result::Result<Self, String> {
        let name = raw.trim();
        match name.chars().count() {
            0 => Err("name is required".into()),
            1..=200 => Ok(Name(name.to_string())),
            _ => Err("name is over 200 characters".into()),
        }
    }
}

/// A lowercased address with one @, something on each side, and no spaces.
#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Email(String);

impl TryFrom<String> for Email {
    type Error = String;
    fn try_from(raw: String) -> std::result::Result<Self, String> {
        let email = raw.trim().to_lowercase();
        let valid = email.len() <= 254
            && !email.contains(char::is_whitespace)
            && matches!(email.split_once('@'), Some((user, domain))
                if !user.is_empty() && domain.contains('.') && !domain.contains('@'));
        if valid { Ok(Email(email)) } else { Err(format!("invalid email {raw:?}")) }
    }
}
