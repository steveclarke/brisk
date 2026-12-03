use brisk::sqlite::Cx;
use brisk::{Response, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct NewPayment {
    amount_cents: Cents,
}

#[derive(Serialize)]
pub struct Receipt {
    payment_id: i64,
    member_id: i64,
    amount_cents: i64,
    balance_cents: i64,
}

/// POST /members/:id/payments {"amount_cents"} — records the payment and lowers the member's
/// balance in one transaction. 404 for an unknown member; nothing is written.
pub async fn create(cx: Cx) -> Result {
    let member_id: i64 = cx.param("id")?;
    let payment: NewPayment = cx.json()?;
    let amount = payment.amount_cents.0;

    let mut tx = cx.transaction().await?;
    let balance_cents = sqlx::query_scalar!(
        "update members set balance_cents = balance_cents - $2 where id = $1
         returning balance_cents as \"balance_cents!\"",
        member_id,
        amount
    )
    .fetch_one(&mut *tx)
    .await?;
    let payment_id = sqlx::query_scalar!(
        "insert into payments (member_id, amount_cents) values ($1, $2) returning id as \"id!\"",
        member_id,
        amount
    )
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Response::created(&Receipt { payment_id, member_id, amount_cents: amount, balance_cents }))
}

/// A positive amount of at most $100,000.00.
#[derive(Deserialize)]
#[serde(try_from = "i64")]
pub struct Cents(i64);

impl TryFrom<i64> for Cents {
    type Error = String;
    fn try_from(n: i64) -> std::result::Result<Self, String> {
        match n {
            1..=10_000_000 => Ok(Cents(n)),
            _ => Err(format!("amount_cents must be 1 to 10000000, got {n}")),
        }
    }
}
