use bytes::Bytes;
use http_body_util::Full;
use hyper::{StatusCode, header};
use serde::Serialize;

/// An HTTP response. Built with one of the constructors, optionally re-statused.
#[derive(Debug, Clone)]
pub struct Response {
    status: StatusCode,
    content_type: &'static str,
    body: Bytes,
}

impl Response {
    /// 200 with a JSON body.
    pub fn json<T: Serialize + ?Sized>(value: &T) -> Response {
        match serde_json::to_vec(value) {
            Ok(body) => Response::new(StatusCode::OK, "application/json", body),
            Err(e) => Response::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "application/json",
                format!(r#"{{"error":"cannot serialize response: {e}"}}"#),
            ),
        }
    }

    /// 201 with a JSON body: the record that was just created.
    pub fn created<T: Serialize + ?Sized>(value: &T) -> Response {
        Response::json(value).with_status(StatusCode::CREATED)
    }

    /// 200 with an HTML body.
    pub fn html(body: impl Into<String>) -> Response {
        Response::new(StatusCode::OK, "text/html; charset=utf-8", body.into())
    }

    /// 200 with a plain-text body.
    pub fn text(body: impl Into<String>) -> Response {
        Response::new(StatusCode::OK, "text/plain; charset=utf-8", body.into())
    }

    /// 204 with no body.
    pub fn no_content() -> Response {
        Response::new(StatusCode::NO_CONTENT, "text/plain", Bytes::new())
    }

    pub fn with_status(mut self, status: StatusCode) -> Response {
        self.status = status;
        self
    }

    pub fn status(&self) -> StatusCode {
        self.status
    }

    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The body parsed as JSON, for tests. Panics if it is not JSON.
    pub fn json_body(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).expect("response body is not JSON")
    }

    fn new(status: StatusCode, content_type: &'static str, body: impl Into<Bytes>) -> Response {
        Response { status, content_type, body: body.into() }
    }

    pub(crate) fn into_hyper(self) -> hyper::Response<Full<Bytes>> {
        let mut response = hyper::Response::new(Full::new(self.body));
        *response.status_mut() = self.status;
        response
            .headers_mut()
            .insert(header::CONTENT_TYPE, header::HeaderValue::from_static(self.content_type));
        response
    }
}
