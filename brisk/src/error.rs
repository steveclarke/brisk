use std::fmt;

use hyper::StatusCode;

use crate::Response;

/// Everything a handler can fail with. Each variant maps to exactly one HTTP status.
#[derive(Debug)]
pub enum Error {
    /// 400: the request is malformed (bad path parameter, broken JSON).
    BadRequest(String),
    /// 404: no such route or record.
    NotFound,
    /// 405: the path exists, but not for this method.
    MethodNotAllowed,
    /// 409: the change conflicts with existing data (a unique constraint).
    Conflict(String),
    /// 413: the body is over the size limit.
    PayloadTooLarge,
    /// 422: well-formed input that breaks a rule (an invalid email, a negative amount).
    Unprocessable(String),
    /// 500: a bug or an outage. The detail is logged and never sent to the client.
    Internal(String),
}

impl Error {
    pub fn status(&self) -> StatusCode {
        match self {
            Error::BadRequest(_) => StatusCode::BAD_REQUEST,
            Error::NotFound => StatusCode::NOT_FOUND,
            Error::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Error::Conflict(_) => StatusCode::CONFLICT,
            Error::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Error::Unprocessable(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Error::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The `{"error": "..."}` body every brisk error response carries.
    pub fn into_response(self) -> Response {
        let message = match &self {
            Error::BadRequest(m) | Error::Conflict(m) | Error::Unprocessable(m) => m.clone(),
            Error::NotFound => "not found".into(),
            Error::MethodNotAllowed => "method not allowed".into(),
            Error::PayloadTooLarge => "payload too large".into(),
            Error::Internal(detail) => {
                eprintln!("brisk: internal error: {detail}");
                "internal server error".into()
            }
        };
        Response::json(&serde_json::json!({ "error": message })).with_status(self.status())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {self:?}", self.status())
    }
}

impl std::error::Error for Error {}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        match &error {
            sqlx::Error::RowNotFound => Error::NotFound,
            sqlx::Error::Database(db) if db.is_unique_violation() => {
                Error::Conflict("already exists".into())
            }
            sqlx::Error::Database(db) if db.is_foreign_key_violation() => {
                Error::Unprocessable("refers to a record that does not exist".into())
            }
            sqlx::Error::Database(db) if db.is_check_violation() => {
                Error::Unprocessable(db.message().to_string())
            }
            _ => Error::Internal(error.to_string()),
        }
    }
}
