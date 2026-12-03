use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use bytes::Bytes;
use hyper::Method;

use crate::{Cx, Db, Error, Postgres, Response, Result, TestClient};

type BoxFuture = Pin<Box<dyn Future<Output = Result> + Send>>;
type Handler<D> = Arc<dyn Fn(Cx<D>) -> BoxFuture + Send + Sync>;

enum Segment {
    Literal(&'static str),
    Param(&'static str),
}

struct Route<D: sqlx::Database> {
    method: Method,
    pattern: &'static str,
    segments: Vec<Segment>,
    handler: Handler<D>,
}

/// A brisk application: a database pool and a route table. Cheap to clone.
pub struct App<D: sqlx::Database = Postgres> {
    inner: Arc<Inner<D>>,
}

impl<D: sqlx::Database> Clone for App<D> {
    fn clone(&self) -> Self {
        App { inner: self.inner.clone() }
    }
}

struct Inner<D: sqlx::Database> {
    db: Db<D>,
    routes: Vec<Route<D>>,
}

impl<D: sqlx::Database> App<D> {
    pub fn new(db: Db<D>) -> App<D> {
        App { inner: Arc::new(Inner { db, routes: Vec::new() }) }
    }

    pub fn get<F, Fut>(self, pattern: &'static str, handler: F) -> App<D>
    where
        F: Fn(Cx<D>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result> + Send + 'static,
    {
        self.route(Method::GET, pattern, handler)
    }

    pub fn post<F, Fut>(self, pattern: &'static str, handler: F) -> App<D>
    where
        F: Fn(Cx<D>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result> + Send + 'static,
    {
        self.route(Method::POST, pattern, handler)
    }

    pub fn put<F, Fut>(self, pattern: &'static str, handler: F) -> App<D>
    where
        F: Fn(Cx<D>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result> + Send + 'static,
    {
        self.route(Method::PUT, pattern, handler)
    }

    pub fn patch<F, Fut>(self, pattern: &'static str, handler: F) -> App<D>
    where
        F: Fn(Cx<D>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result> + Send + 'static,
    {
        self.route(Method::PATCH, pattern, handler)
    }

    pub fn delete<F, Fut>(self, pattern: &'static str, handler: F) -> App<D>
    where
        F: Fn(Cx<D>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result> + Send + 'static,
    {
        self.route(Method::DELETE, pattern, handler)
    }

    /// A client that calls the app directly, with no network, for tests.
    pub fn test(&self) -> TestClient<D> {
        TestClient::new(self.clone())
    }

    /// Adds a route. Panics at startup on a malformed or duplicate pattern, so a bad route
    /// table never reaches a request.
    fn route<F, Fut>(self, method: Method, pattern: &'static str, handler: F) -> App<D>
    where
        F: Fn(Cx<D>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result> + Send + 'static,
    {
        assert!(pattern.starts_with('/'), "brisk: route {pattern:?} must start with /");
        let segments: Vec<Segment> = split(pattern)
            .map(|s| match s.strip_prefix(':') {
                Some("") => panic!("brisk: empty parameter name in {pattern:?}"),
                Some(name) => Segment::Param(name),
                None => Segment::Literal(s),
            })
            .collect();

        let mut inner = Arc::try_unwrap(self.inner)
            .unwrap_or_else(|_| panic!("brisk: add routes before cloning or serving the app"));
        assert!(
            !inner.routes.iter().any(|r| r.method == method && r.pattern == pattern),
            "brisk: duplicate route {method} {pattern}"
        );
        let handler: Handler<D> = Arc::new(move |cx| Box::pin(handler(cx)));
        inner.routes.push(Route { method, pattern, segments, handler });
        App { inner: Arc::new(inner) }
    }

    /// Routes one request and runs its handler. Every error becomes its response here.
    pub(crate) async fn dispatch(
        &self,
        method: Method,
        path: &str,
        query: Option<&str>,
        body: Bytes,
    ) -> Response {
        let mut path_matched = false;
        for route in &self.inner.routes {
            let Some(params) = match_path(&route.segments, path) else { continue };
            if route.method != method {
                path_matched = true;
                continue;
            }
            let cx = Cx::new(
                self.inner.db.clone(),
                method,
                path.to_string(),
                query.map(str::to_string),
                params,
                body,
            );
            return (route.handler)(cx).await.unwrap_or_else(Error::into_response);
        }
        let error = if path_matched { Error::MethodNotAllowed } else { Error::NotFound };
        error.into_response()
    }
}

fn split(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|s| !s.is_empty())
}

fn match_path(segments: &[Segment], path: &str) -> Option<Vec<(&'static str, String)>> {
    let mut params = Vec::new();
    let mut parts = split(path);
    for segment in segments {
        let part = parts.next()?;
        match segment {
            Segment::Literal(literal) if *literal == part => {}
            Segment::Literal(_) => return None,
            Segment::Param(name) => params.push((*name, part.to_string())),
        }
    }
    parts.next().is_none().then_some(params)
}
