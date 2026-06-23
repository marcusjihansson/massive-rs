//! Response models for the forex asset class.

use serde::{Deserialize, Serialize};

pub use crate::models::common::AggregateResponse;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ForexQuote {
    pub ask: Option<f64>,
    pub bid: Option<f64>,
    pub exchange: Option<i64>,
    pub timestamp: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CurrencyConversion {
    pub converted: f64,
    pub from: String,
    #[serde(rename = "initialAmount")]
    pub initial_amount: f64,
    pub last: ForexQuote,
    pub request_id: Option<String>,
    pub status: String,
    pub symbol: String,
    pub to: String,
}
