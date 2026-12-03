use std::convert::Infallible;

use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use crate::{App, Error};

/// Request bodies over this size are refused with 413.
const BODY_LIMIT: usize = 1024 * 1024;

impl<D: sqlx::Database> App<D> {
    /// Serves the app on `addr` (such as `"127.0.0.1:4567"`) until the process stops. Each
    /// connection runs on its own task across every core.
    pub async fn serve(self, addr: &str) -> std::io::Result<()> {
        let listener = TcpListener::bind(addr).await?;
        eprintln!("brisk: listening on http://{}", listener.local_addr()?);
        loop {
            let stream = match listener.accept().await {
                Ok((stream, _)) => stream,
                Err(e) => {
                    eprintln!("brisk: accept failed: {e}");
                    continue;
                }
            };
            let _ = stream.set_nodelay(true);
            let app = self.clone();
            tokio::spawn(async move {
                let service = service_fn(move |request| {
                    let app = app.clone();
                    async move { Ok::<_, Infallible>(app.handle(request).await) }
                });
                // A client hanging up mid-request is not an application error.
                let _ = http1::Builder::new().serve_connection(TokioIo::new(stream), service).await;
            });
        }
    }

    async fn handle(
        &self,
        request: hyper::Request<Incoming>,
    ) -> hyper::Response<http_body_util::Full<bytes::Bytes>> {
        let (parts, body) = request.into_parts();
        let body = match Limited::new(body, BODY_LIMIT).collect().await {
            Ok(collected) => collected.to_bytes(),
            Err(e) if e.is::<http_body_util::LengthLimitError>() => {
                return Error::PayloadTooLarge.into_response().into_hyper();
            }
            Err(e) => {
                return Error::BadRequest(format!("cannot read body: {e}"))
                    .into_response()
                    .into_hyper();
            }
        };
        self.dispatch(parts.method, parts.uri.path(), parts.uri.query(), body)
            .await
            .into_hyper()
    }
}
