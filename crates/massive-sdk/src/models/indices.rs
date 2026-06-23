//! Response models for the indices asset class.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IndicesAggregateBar {
    #[serde(rename = "c")]
    pub close: Option<f64>,
    #[serde(rename = "h")]
    pub high: Option<f64>,
    #[serde(rename = "l")]
    pub low: Option<f64>,
    #[serde(rename = "o")]
    pub open: Option<f64>,
    #[serde(rename = "t")]
    pub timestamp: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IndicesAggregateResponse {
    pub count: Option<i64>,
    #[serde(rename = "queryCount")]
    pub query_count: i64,
    pub request_id: Option<String>,
    #[serde(rename = "resultsCount")]
    pub results_count: i64,
    pub results: Option<Vec<IndicesAggregateBar>>,
    pub status: String,
    pub ticker: String,
}
