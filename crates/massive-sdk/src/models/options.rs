//! Response models for the options asset class.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AdditionalUnderlying {
    pub amount: f64,
    pub r#type: String,
    pub underlying: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionsContract {
    pub additional_underlyings: Option<Vec<AdditionalUnderlying>>,
    pub cfi: Option<String>,
    pub contract_type: Option<String>,
    pub correction: Option<i64>,
    pub exercise_style: Option<String>,
    pub expiration_date: Option<String>,
    pub primary_exchange: Option<String>,
    pub shares_per_contract: Option<f64>,
    pub strike_price: Option<f64>,
    pub ticker: String,
    pub underlying_ticker: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionsContractResponse {
    pub request_id: Option<String>,
    pub results: OptionsContract,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionDay {
    pub change: Option<f64>,
    #[serde(rename = "change_percent")]
    pub change_percent: Option<f64>,
    pub close: Option<f64>,
    pub high: Option<f64>,
    pub last_updated: Option<i64>,
    pub low: Option<f64>,
    pub open: Option<f64>,
    #[serde(rename = "previous_close")]
    pub previous_close: Option<f64>,
    pub volume: Option<f64>,
    pub vwap: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionDetails {
    pub contract_type: Option<String>,
    pub exercise_style: Option<String>,
    pub expiration_date: Option<String>,
    pub shares_per_contract: Option<f64>,
    pub strike_price: Option<f64>,
    pub ticker: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionGreeks {
    pub delta: Option<f64>,
    pub gamma: Option<f64>,
    pub theta: Option<f64>,
    pub vega: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionLastQuote {
    pub ask: Option<f64>,
    pub ask_size: Option<f64>,
    pub bid: Option<f64>,
    pub bid_size: Option<f64>,
    pub last_updated: Option<i64>,
    pub midpoint: Option<f64>,
    pub timeframe: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionLastTrade {
    pub conditions: Option<Vec<i64>>,
    pub decimal_size: Option<String>,
    pub exchange: Option<i64>,
    pub price: Option<f64>,
    pub sip_timestamp: Option<i64>,
    pub size: Option<f64>,
    pub timeframe: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionUnderlyingAsset {
    pub change_to_break_even: Option<f64>,
    pub last_updated: Option<i64>,
    pub price: Option<f64>,
    pub ticker: String,
    pub timeframe: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionChainResult {
    pub break_even_price: Option<f64>,
    pub day: Option<OptionDay>,
    pub details: Option<OptionDetails>,
    pub fmv: Option<f64>,
    #[serde(rename = "fmv_last_updated")]
    pub fmv_last_updated: Option<i64>,
    pub greeks: Option<OptionGreeks>,
    pub implied_volatility: Option<f64>,
    pub last_quote: Option<OptionLastQuote>,
    pub last_trade: Option<OptionLastTrade>,
    pub open_interest: Option<f64>,
    pub underlying_asset: Option<OptionUnderlyingAsset>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionChainResponse {
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<OptionChainResult>>,
    pub status: String,
}

/// Response from `/v3/snapshot/options/{underlyingAsset}/{optionContract}`.
///
/// Same shape as [`OptionChainResult`] but returned as a single object
/// (the option-contract snapshot endpoint) instead of an array (the
/// option-chain endpoint).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionContractSnapshotResponse {
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<OptionChainResult>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct OptionContractSummary {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "underlying_ticker")]
    pub underlying_ticker: Option<String>,
    #[serde(default, rename = "expiration_date")]
    pub expiration_date: Option<String>,
    #[serde(default, rename = "contract_type")]
    pub contract_type: Option<String>,
    #[serde(default, rename = "strike_price")]
    pub strike_price: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AllContractsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<OptionContractSummary>>,
    pub status: String,
}

impl Paged for OptionChainResponse {
    type Item = OptionChainResult;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for AllContractsResponse {
    type Item = OptionContractSummary;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
