use thiserror::Error;

/// Maximum number of bytes of an error body retained in [`MassiveError::ApiError`].
///
/// Server error bodies can be arbitrarily large; keeping them verbatim risks
/// unbounded memory growth in logs and error chains. We truncate to a
/// display-friendly cap at construction time. The full body is never needed
/// programmatically — `request_id` is extracted first, and only the leading
/// excerpt is kept for diagnostics.
const MAX_ERROR_BODY_BYTES: usize = 4096;

/// Truncate `body` to [`MAX_ERROR_BODY_BYTES`], leaving room for an ellipsis
/// marker when truncation occurs.
fn truncate_body(body: String) -> String {
    if body.len() <= MAX_ERROR_BODY_BYTES {
        body
    } else {
        // Truncate at a char boundary near the cap to avoid splitting UTF-8.
        let mut cut = MAX_ERROR_BODY_BYTES;
        while !body.is_char_boundary(cut) {
            cut -= 1;
        }
        let mut truncated = body[..cut].to_string();
        truncated.push_str("…<truncated>");
        truncated
    }
}

/// Errors returned by the Massive SDK.
///
/// This enum is [`#[non_exhaustive]`](https://doc.rust-lang.org/reference/attributes/type_system.html#the-non_exhaustive-attribute):
/// adding new variants in a minor release is **not** a breaking change, so
/// match arms should include a `_` fallback when they need to be exhaustive.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MassiveError {
    #[error("http transport error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("json deserialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("missing api key")]
    MissingApiKey,

    #[error("unauthorized — check your MASSIVE_API_KEY")]
    Unauthorized,

    #[error("forbidden — the api key lacks permission for this resource")]
    Forbidden,

    #[error("not found")]
    NotFound,

    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("rate limited — wait before retrying")]
    RateLimited,

    #[error("api error {status}: {body}")]
    ApiError {
        status: u16,
        body: String,
        request_id: Option<String>,
    },

    #[error("{0}")]
    Other(String),
}

impl MassiveError {
    /// Build the canonical [`MassiveError::ApiError`] variant, truncating the
    /// body to a bounded length so it cannot grow unbounded. Use this instead
    /// of constructing the struct variant directly.
    pub(crate) fn api_error(status: u16, body: String, request_id: Option<String>) -> Self {
        MassiveError::ApiError {
            status,
            body: truncate_body(body),
            request_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_body_keeps_short_bodies_unchanged() {
        let s = "short body".to_string();
        assert_eq!(truncate_body(s.clone()), s);
    }

    #[test]
    fn truncate_body_caps_long_bodies_with_marker() {
        let s = "x".repeat(MAX_ERROR_BODY_BYTES * 2);
        let out = truncate_body(s);
        assert!(out.len() < MAX_ERROR_BODY_BYTES + 32);
        assert!(out.ends_with("…<truncated>"));
    }

    #[test]
    fn truncate_body_respects_char_boundary() {
        // Build a body that ends mid-multibyte-sequence at the cap.
        let prefix = "é".repeat(MAX_ERROR_BODY_BYTES); // 'é' is 2 bytes
        let out = truncate_body(prefix);
        // The truncated string must be valid UTF-8 (no panic) and carry the marker.
        assert!(out.ends_with("…<truncated>"));
    }

    #[test]
    fn api_error_truncates_body() {
        let big = "y".repeat(MAX_ERROR_BODY_BYTES * 3);
        let err = MassiveError::api_error(500, big, None);
        match err {
            MassiveError::ApiError { body, .. } => {
                assert!(body.ends_with("…<truncated>"));
                assert!(body.len() < MAX_ERROR_BODY_BYTES + 32);
            }
            _ => panic!("expected ApiError variant"),
        }
    }
}
