use std::str::FromStr;

use bytes::Bytes;
use hyper::Method;
use serde::de::DeserializeOwned;

use crate::{Db, Error, Postgres};

/// The request context every handler receives: the database and the parsed request.
pub struct Cx<D: sqlx::Database = Postgres> {
    /// The shared database pool. For a transaction, use `cx.transaction()`.
    pub db: Db<D>,
    method: Method,
    path: String,
    query: Option<String>,
    params: Vec<(&'static str, String)>,
    body: Bytes,
}

impl<D: sqlx::Database> Cx<D> {
    pub(crate) fn new(
        db: Db<D>,
        method: Method,
        path: String,
        query: Option<String>,
        params: Vec<(&'static str, String)>,
        body: Bytes,
    ) -> Cx<D> {
        Cx { db, method, path, query, params, body }
    }

    /// A path parameter (`:id` in `/members/:id`) parsed into `T`. Unparseable is 400.
    pub fn param<T: FromStr>(&self, name: &str) -> Result<T, Error> {
        let raw = self
            .params
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
            .ok_or_else(|| Error::Internal(format!("route has no parameter :{name}")))?;
        raw.parse()
            .map_err(|_| Error::BadRequest(format!("invalid :{name} {raw:?}")))
    }

    /// The query string parsed into `T`. A rule broken by `T`'s own types is 422.
    pub fn query<T: DeserializeOwned>(&self) -> Result<T, Error> {
        serde_urlencoded::from_str(self.query.as_deref().unwrap_or(""))
            .map_err(|e| Error::Unprocessable(e.to_string()))
    }

    /// The JSON body parsed into `T`. Broken JSON is 400; valid JSON that breaks `T`'s rules
    /// (a missing field, an invalid email) is 422.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, Error> {
        serde_json::from_slice(&self.body).map_err(|e| match e.classify() {
            serde_json::error::Category::Data => Error::Unprocessable(e.to_string()),
            _ => Error::BadRequest(format!("invalid JSON: {e}")),
        })
    }

    /// Begins a transaction; commit it with `tx.commit().await?`. On SQLite this is
    /// `BEGIN IMMEDIATE`, which takes the write lock up front, so a busy database makes the
    /// request wait rather than fail halfway through (Rails 8 does the same).
    pub async fn transaction(&self) -> Result<sqlx::Transaction<'static, D>, Error> {
        let tx = if D::NAME == "SQLite" {
            self.db.begin_with("BEGIN IMMEDIATE").await
        } else {
            self.db.begin().await
        };
        Ok(tx?)
    }

    pub fn method(&self) -> &Method {
        &self.method
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}
