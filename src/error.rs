// error.rs — one error enum, mapped to REST status codes and MCP error objects. Mechanical
// derive (thiserror-shaped, hand-rolled here to keep the dependency list short for the
// skeleton) over a taxonomy this crate authored, not one a crate invented for it.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::fmt;

#[derive(Debug)]
pub enum StoreError {
    /// The requested stack/slug pair does not exist.
    NotFound,
    /// A reader's cursor names a row this stack no longer has: the stack was emptied or replaced
    /// since it last read, so what it kept is not a prefix of this log. It must read from the start.
    StaleCursor,
    /// Underlying Postgres error, opaque to the caller beyond "the store failed".
    Db(sqlx::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::NotFound => write!(f, "not found"),
            StoreError::StaleCursor => write!(
                f,
                "cursor names a row this stack no longer has: read from the start"
            ),
            StoreError::Db(e) => write!(f, "store error: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<sqlx::Error> for StoreError {
    fn from(e: sqlx::Error) -> Self {
        StoreError::Db(e)
    }
}

// Note deliberately absent: no `SlugCollision` variant. A colliding (stack, slug) lay is not an
// error — it's an inert append (Society::lay's own `bool`, see wire::LayResult). Only genuine
// failures (not-found reads, DB faults) are errors here.

impl IntoResponse for StoreError {
    fn into_response(self) -> Response {
        let status = match self {
            StoreError::NotFound => StatusCode::NOT_FOUND,
            StoreError::StaleCursor => StatusCode::CONFLICT,
            StoreError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, self.to_string()).into_response()
    }
}
