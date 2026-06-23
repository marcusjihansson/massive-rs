//! The top-level HTTP client and asset accessors.

use crate::error::MassiveError;
use reqwest::Client;
use std::time::Duration;

/// Default per-request timeout (30 seconds).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

const BASE_URL: &str = "https://api.massive.com";

/// Default maximum number of retry attempts for transient failures.
#[cfg(feature = "retry")]
const DEFAULT_MAX_RETRIES: u32 = 3;

/// The Massive REST API client.
///
/// Construct one with your API key, then call the asset accessor for the
/// data you need (`stocks()`, `crypto()`, `forex()`, etc.).
///
/// The `api_key` is never revealed by `Debug` formatting: a `MassiveClient`
/// prints `api_key: "<redacted>"` so logging a client (or a panic message)
/// cannot leak credentials.
#[derive(Clone)]
pub struct MassiveClient {
    api_key: String,
    http_client: Client,
    base_url: String,
    #[cfg(feature = "retry")]
    max_retries: u32,
}

impl std::fmt::Debug for MassiveClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never expose the raw api_key via Debug — redact it so that
        // `{:?}` logs and panic messages cannot leak credentials.
        f.debug_struct("MassiveClient")
            .field("api_key", &"<redacted>")
            .field("http_client", &self.http_client)
            .field("base_url", &self.base_url)
            .finish()
    }
}

/// A builder for [`MassiveClient`] with configurable transport options.
///
/// Created via [`MassiveClient::builder`]. Lets you override the per-request
/// timeout, base URL, and (when the `retry` feature is enabled) the retry
/// policy without juggling constructor argument lists.
///
/// # Base URL resolution
///
/// The base URL is resolved with this precedence at build time:
/// 1. an explicit value set via [`MassiveClientBuilder::base_url`];
/// 2. the `MASSIVE_BASE_URL` environment variable (if non-empty);
/// 3. the production default `https://api.massive.com`.
pub struct MassiveClientBuilder {
    api_key: String,
    base_url: Option<String>,
    timeout: Duration,
    #[cfg(feature = "retry")]
    max_retries: u32,
}

impl MassiveClientBuilder {
    /// Begin building a client authenticated with `api_key`.
    #[must_use]
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: None,
            timeout: DEFAULT_TIMEOUT,
            #[cfg(feature = "retry")]
            max_retries: DEFAULT_MAX_RETRIES,
        }
    }

    /// Override the per-request timeout (default: 30s).
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Override the base URL. When unset, the builder honors the
    /// `MASSIVE_BASE_URL` environment variable (see the type-level docs).
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Set the maximum number of retry attempts for transient failures
    /// (HTTP 429 and 5xx). Only available when the `retry` feature is enabled.
    #[cfg(feature = "retry")]
    #[must_use]
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Finalize and build the client.
    pub fn build(self) -> Result<MassiveClient, MassiveError> {
        let base_url = self
            .base_url
            .or_else(|| {
                std::env::var("MASSIVE_BASE_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| BASE_URL.to_string());

        let http_client = Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(MassiveError::from)?;

        Ok(MassiveClient {
            api_key: self.api_key,
            http_client,
            base_url,
            #[cfg(feature = "retry")]
            max_retries: self.max_retries,
        })
    }
}

impl MassiveClient {
    /// Create a client that talks to the production Massive API at
    /// `https://api.massive.com`.
    ///
    /// The `api_key` is sent as a bearer token in the `Authorization` header
    /// on every request. The per-request timeout defaults to 30 seconds; to
    /// customize it (or the base URL), use [`MassiveClient::builder`].
    ///
    /// If `MASSIVE_BASE_URL` is set in the environment, it overrides the
    /// production default — handy for pointing at a staging API or a test
    /// mock server.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::builder(api_key)
            .build()
            .expect("building a reqwest client with a 30s timeout must not fail")
    }

    /// Create a client that talks to a custom base URL. Useful for tests
    /// with `wiremock` or for self-hosted Massive-compatible gateways.
    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self::builder(api_key).base_url(base_url).build().unwrap()
    }

    /// Begin a [`MassiveClientBuilder`] for customizing timeout, base URL,
    /// and retry policy.
    #[must_use]
    pub fn builder(api_key: impl Into<String>) -> MassiveClientBuilder {
        MassiveClientBuilder::new(api_key)
    }

    pub(crate) fn get(&self, path_or_url: &str) -> reqwest::RequestBuilder {
        let url = if path_or_url.starts_with("http") {
            path_or_url.to_string()
        } else {
            format!("{}{path_or_url}", self.base_url)
        };

        self.http_client
            .get(url)
            .header("Authorization", format!("Bearer {}", self.api_key))
    }

    /// Send a [`reqwest::RequestBuilder`] and parse the response as `T`.
    ///
    /// When the `retry` feature is enabled, this retries transient failures
    /// (HTTP 429 honoring `Retry-After`, and 5xx responses with exponential
    /// backoff) up to the configured retry budget. Transport errors are also
    /// retried under the `retry` feature.
    #[tracing::instrument(skip(self, request))]
    pub(crate) async fn execute<T: serde::de::DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, MassiveError> {
        #[cfg(feature = "retry")]
        {
            self.execute_with_retry(request).await
        }
        #[cfg(not(feature = "retry"))]
        {
            let response = request.send().await?;
            Self::parse_response(response).await
        }
    }

    #[cfg(feature = "retry")]
    async fn execute_with_retry<T: serde::de::DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, MassiveError> {
        let max_retries = self.max_retries;
        for attempt in 0..=max_retries {
            let response = request
                .try_clone()
                .ok_or_else(|| {
                    MassiveError::Other("request is not retryable (cannot be cloned)".into())
                })?
                .send()
                .await;

            let response = match response {
                Ok(r) => r,
                Err(e) => {
                    if attempt < max_retries && should_retry_transport_error(&e) {
                        let delay = backoff_delay(attempt, None);
                        tracing::warn!(
                            attempt,
                            delay_ms = delay.as_millis() as u64,
                            "transport error; retrying"
                        );
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    return Err(MassiveError::from(e));
                }
            };

            let status = response.status();
            if status.is_success() {
                return Self::parse_response(response).await;
            }

            let should_retry_status = should_retry_status(status);
            if should_retry_status && attempt < max_retries {
                let retry_after = response
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok());
                let delay = backoff_delay(attempt, retry_after);
                tracing::warn!(
                    attempt,
                    status = status.as_u16(),
                    delay_ms = delay.as_millis() as u64,
                    "retryable status; retrying"
                );
                // Drain the error body so the connection can be reused.
                let _ = response.bytes().await;
                tokio::time::sleep(delay).await;
                continue;
            }

            return Self::parse_response(response).await;
        }
        unreachable!("retry loop is bounded by max_retries");
    }

    pub(crate) async fn parse_response<T: serde::de::DeserializeOwned>(
        response: reqwest::Response,
    ) -> Result<T, MassiveError> {
        let status = response.status();

        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let request_id = extract_request_id(&body);
            return Err(match status.as_u16() {
                400 => MassiveError::BadRequest(body),
                401 => MassiveError::Unauthorized,
                403 => MassiveError::Forbidden,
                404 => MassiveError::NotFound,
                429 => MassiveError::RateLimited,
                _ => MassiveError::api_error(status.as_u16(), body, request_id),
            });
        }

        Ok(response.json().await?)
    }

    pub(crate) async fn get_json<T: serde::de::DeserializeOwned>(
        &self,
        path_or_url: &str,
    ) -> Result<T, MassiveError> {
        self.execute(self.get(path_or_url)).await
    }

    /// Accessor for U.S. stock market data (37 endpoints).
    pub fn stocks(&self) -> crate::endpoints::stocks::StocksClient<'_> {
        crate::endpoints::stocks::StocksClient::new(self)
    }

    /// Accessor for U.S. options market data (16 endpoints).
    pub fn options(&self) -> crate::endpoints::options::OptionsClient<'_> {
        crate::endpoints::options::OptionsClient::new(self)
    }

    /// Accessor for U.S. futures market data (9 endpoints).
    pub fn futures(&self) -> crate::endpoints::futures::FuturesClient<'_> {
        crate::endpoints::futures::FuturesClient::new(self)
    }

    /// Accessor for cryptocurrency market data (18 endpoints).
    pub fn crypto(&self) -> crate::endpoints::crypto::CryptoClient<'_> {
        crate::endpoints::crypto::CryptoClient::new(self)
    }

    /// Accessor for foreign exchange market data (16 endpoints).
    pub fn forex(&self) -> crate::endpoints::forex::ForexClient<'_> {
        crate::endpoints::forex::ForexClient::new(self)
    }

    /// Accessor for indices market data (14 endpoints).
    pub fn indices(&self) -> crate::endpoints::indices::IndicesClient<'_> {
        crate::endpoints::indices::IndicesClient::new(self)
    }

    /// Accessor for U.S. economic indicators from the Federal Reserve
    /// (4 endpoints: inflation, inflation expectations, labor market,
    /// treasury yields).
    pub fn economic_indicators(
        &self,
    ) -> crate::endpoints::economic_indicators::EconomicIndicatorsClient<'_> {
        crate::endpoints::economic_indicators::EconomicIndicatorsClient::new(self)
    }

    /// Accessor for alternative data — Fable Data's European consumer
    /// spending merchant aggregates and hierarchy.
    pub fn alternative(&self) -> crate::endpoints::alternative::AlternativeClient<'_> {
        crate::endpoints::alternative::AlternativeClient::new(self)
    }

    /// Accessor for third-party partner data (Benzinga, ETF Global, TMX).
    /// The returned [`crate::endpoints::partners::PartnersClient`] has three
    /// sub-accessors: `.benzinga()`, `.etf_global()`, `.tmx()`.
    pub fn partners(&self) -> crate::endpoints::partners::PartnersClient<'_> {
        crate::endpoints::partners::PartnersClient::new(self)
    }
}

#[cfg(feature = "retry")]
fn should_retry_status(status: reqwest::StatusCode) -> bool {
    status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

#[cfg(feature = "retry")]
fn should_retry_transport_error(e: &reqwest::Error) -> bool {
    e.is_timeout() || e.is_connect() || e.is_request()
}

/// Compute a backoff delay for the given attempt, honoring a `Retry-After`
/// hint (in seconds) when one is present.
///
/// Uses deterministic exponential backoff (`2^(attempt+1)` seconds, capped at
/// 60s). Jitter is intentionally omitted so the behavior is predictable and
/// easy to audit and test; a future `ratelimit` feature may add a token-bucket
/// limiter with randomized jitter (see the architecture notes in ROADMAP.md).
#[cfg(feature = "retry")]
fn backoff_delay(attempt: u32, retry_after_seconds: Option<u64>) -> Duration {
    if let Some(secs) = retry_after_seconds {
        return Duration::from_secs(secs);
    }
    let base = 2u64.pow(attempt.min(5) + 1); // 2s, 4s, 8s, 16s, 32s, 64s
    Duration::from_secs(base).min(Duration::from_secs(60))
}

/// Try to pull `request_id` out of an error body (JSON).
/// Returns `None` if the body isn't JSON or has no `request_id` field.
fn extract_request_id(body: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("request_id")?.as_str().map(String::from))
}

#[cfg(test)]
mod tests {
    use super::MassiveClient;

    #[test]
    fn debug_redacts_api_key() {
        let client = MassiveClient::new("super-secret-key-12345");
        let rendered = format!("{client:?}");
        assert!(
            !rendered.contains("super-secret-key-12345"),
            "Debug leaked the api key: {rendered}"
        );
        assert!(
            rendered.contains("<redacted>"),
            "expected redaction in: {rendered}"
        );
    }

    #[test]
    fn debug_redacts_api_key_with_base_url() {
        let client = MassiveClient::with_base_url("super-secret-key-12345", "https://example.test");
        let rendered = format!("{client:?}");
        assert!(
            !rendered.contains("super-secret-key-12345"),
            "Debug leaked the api key: {rendered}"
        );
    }
}
