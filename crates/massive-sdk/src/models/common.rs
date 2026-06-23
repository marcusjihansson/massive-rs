//! Common response models shared across asset classes.
//!
//! ## Numeric precision (F12)
//!
//! All price, volume, and amount fields are `f64`. This matches the JSON
//! wire format (numbers) and is sufficient for display and analytics, but
//! `f64` is **not** safe for exact monetary arithmetic (e.g. comparing
//! balances, computing fees). If you need exact decimal math, enable the
//! SDK's `decimal` feature (planned) or convert at the boundary with
//! `rust_decimal::Decimal::try_from` / `rust_decimal::Decimal::from_f64_retain`.
//! The `f64` choice trades precision for simplicity and zero extra deps;
//! a future `decimal` feature will add `rust_decimal::Decimal` aliases
//! behind a feature flag so callers can opt in without a breaking change.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AggregateBar {
    #[serde(rename = "v")]
    pub volume: Option<f64>,

    #[serde(rename = "vw")]
    pub vwap: Option<f64>,

    #[serde(rename = "o")]
    pub open: Option<f64>,

    #[serde(rename = "c")]
    pub close: Option<f64>,

    #[serde(rename = "h")]
    pub high: Option<f64>,

    #[serde(rename = "l")]
    pub low: Option<f64>,

    #[serde(rename = "t")]
    pub timestamp: i64,

    #[serde(rename = "n")]
    pub num_trades: Option<i64>,

    #[serde(rename = "otc")]
    pub otc: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AggregateResponse {
    pub ticker: String,
    pub adjusted: bool,

    #[serde(rename = "queryCount")]
    pub query_count: i64,

    #[serde(rename = "resultsCount")]
    pub results_count: i64,

    pub results: Option<Vec<AggregateBar>>,

    pub status: String,

    pub request_id: Option<String>,

    pub next_url: Option<String>,
}

impl Paged for AggregateResponse {
    type Item = AggregateBar;

    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }

    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
