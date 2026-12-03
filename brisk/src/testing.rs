use bytes::Bytes;
use hyper::Method;

use crate::{App, Postgres, Response};

/// Calls an app directly, with no server or network. Get one from `app.test()`.
pub struct TestClient<D: sqlx::Database = Postgres> {
    app: App<D>,
}

impl<D: sqlx::Database> TestClient<D> {
    pub(crate) fn new(app: App<D>) -> TestClient<D> {
        TestClient { app }
    }

    pub async fn get(&self, path: &str) -> Response {
        self.request(Method::GET, path, Bytes::new()).await
    }

    pub async fn delete(&self, path: &str) -> Response {
        self.request(Method::DELETE, path, Bytes::new()).await
    }

    pub async fn post(&self, path: &str, body: serde_json::Value) -> Response {
        self.request(Method::POST, path, body.to_string().into()).await
    }

    pub async fn put(&self, path: &str, body: serde_json::Value) -> Response {
        self.request(Method::PUT, path, body.to_string().into()).await
    }

    pub async fn patch(&self, path: &str, body: serde_json::Value) -> Response {
        self.request(Method::PATCH, path, body.to_string().into()).await
    }

    /// Any method with a raw body, for cases such as broken JSON.
    pub async fn request(&self, method: Method, path: &str, body: Bytes) -> Response {
        let (path, query) = match path.split_once('?') {
            Some((path, query)) => (path, Some(query)),
            None => (path, None),
        };
        self.app.dispatch(method, path, query, body).await
    }
}
