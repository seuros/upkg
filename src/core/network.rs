#[path = "network/api.rs"]
pub mod api;
#[path = "network/cache.rs"]
pub mod cache;
#[path = "network/download.rs"]
pub mod download;
#[path = "network/retry.rs"]
pub(crate) mod retry;
#[path = "network/tap_formula.rs"]
pub mod tap_formula;

use rama::http::{BodyExtractExt, Response};

use crate::types::Error;

pub(crate) fn ensure_success(response: Response, what: &str) -> Result<Response, Error> {
    if !response.status().is_success() {
        return Err(Error::NetworkFailure {
            message: format!("{what} returned HTTP {}", response.status()),
        });
    }
    Ok(response)
}

pub(crate) async fn read_body(response: Response, what: &str) -> Result<String, Error> {
    response
        .try_into_string()
        .await
        .map_err(|e| Error::NetworkFailure {
            message: format!("failed to read {what}: {e}"),
        })
}
