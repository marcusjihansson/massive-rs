//! Response models for the futures asset class.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesAggregateBar {
    pub close: Option<f64>,
    pub dollar_volume: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub open: Option<f64>,
    pub session_end_date: Option<String>,
    pub settlement_price: Option<f64>,
    pub ticker: String,
    pub transactions: Option<i64>,
    pub volume: Option<i64>,
    pub window_start: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesAggregateResponse {
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesAggregateBar>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesProduct {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub exchange: Option<String>,
    #[serde(default)]
    pub asset_class: Option<String>,
    #[serde(default)]
    pub sector: Option<String>,
    #[serde(default)]
    pub sub_sector: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesProductsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesProduct>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesContract {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub product_code: Option<String>,
    #[serde(default, rename = "expiration_date")]
    pub expiration_date: Option<String>,
    #[serde(default, rename = "contract_period")]
    pub contract_period: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub exchange: Option<String>,
    #[serde(default)]
    pub multiplier: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesContractsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesContract>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesExchange {
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default, rename = "type")]
    pub exchange_type: Option<String>,
    #[serde(default)]
    pub market: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesExchangesResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesExchange>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesSchedule {
    #[serde(default)]
    pub session: Option<String>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
    #[serde(default)]
    pub open: Option<String>,
    #[serde(default)]
    pub close: Option<String>,
    #[serde(default)]
    pub settlement: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesSchedulesResponse {
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesSchedule>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesMarketStatus {
    #[serde(default)]
    pub market: Option<String>,
    #[serde(default, rename = "server_time")]
    pub server_time: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesMarketStatusResponse {
    pub request_id: Option<String>,
    pub results: Option<FuturesMarketStatus>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesContractSnapshot {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "product_code")]
    pub product_code: Option<String>,
    #[serde(default)]
    pub day: Option<FuturesSnapshotDay>,
    #[serde(default, rename = "last_minute")]
    pub last_minute: Option<FuturesSnapshotDay>,
    #[serde(default, rename = "last_trade")]
    pub last_trade: Option<FuturesSnapshotLastTrade>,
    #[serde(default, rename = "last_quote")]
    pub last_quote: Option<FuturesSnapshotLastQuote>,
    #[serde(default, rename = "prev_day")]
    pub prev_day: Option<FuturesSnapshotDay>,
    #[serde(default, rename = "session")]
    pub session: Option<FuturesSnapshotSession>,
    #[serde(default, rename = "details")]
    pub details: Option<FuturesSnapshotDetails>,
    #[serde(default, rename = "settlement_price")]
    pub settlement_price: Option<f64>,
    #[serde(default, rename = "session_end_date")]
    pub session_end_date: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesSnapshotSession {
    #[serde(default)]
    pub change: Option<f64>,
    #[serde(default, rename = "change_percent")]
    pub change_percent: Option<f64>,
    #[serde(default)]
    pub close: Option<f64>,
    #[serde(default)]
    pub high: Option<f64>,
    #[serde(default)]
    pub low: Option<f64>,
    #[serde(default)]
    pub open: Option<f64>,
    #[serde(default, rename = "previous_settlement")]
    pub previous_settlement: Option<f64>,
    #[serde(default, rename = "settlement_price")]
    pub settlement_price: Option<f64>,
    #[serde(default)]
    pub volume: Option<f64>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesSnapshotDetails {
    #[serde(default, rename = "open_interest")]
    pub open_interest: Option<i64>,
    #[serde(default, rename = "settlement_date")]
    pub settlement_date: Option<i64>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesSnapshotDay {
    #[serde(default)]
    pub change: Option<f64>,
    #[serde(default, rename = "change_percent")]
    pub change_percent: Option<f64>,
    #[serde(default)]
    pub close: Option<f64>,
    #[serde(default)]
    pub high: Option<f64>,
    #[serde(default)]
    pub low: Option<f64>,
    #[serde(default)]
    pub open: Option<f64>,
    #[serde(default)]
    pub volume: Option<f64>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesSnapshotLastTrade {
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub size: Option<f64>,
    #[serde(default, rename = "exchange")]
    pub exchange: Option<i64>,
    #[serde(default, rename = "sip_timestamp")]
    pub sip_timestamp: Option<i64>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesSnapshotLastQuote {
    #[serde(default)]
    pub ask: Option<f64>,
    #[serde(default, rename = "ask_size")]
    pub ask_size: Option<f64>,
    #[serde(default)]
    pub bid: Option<f64>,
    #[serde(default, rename = "bid_size")]
    pub bid_size: Option<f64>,
    #[serde(default, rename = "last_updated")]
    pub last_updated: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesContractSnapshotResponse {
    pub request_id: Option<String>,
    pub results: Option<FuturesContractSnapshot>,
    pub status: String,
}

/// Paginated list response from `/futures/v1/snapshot`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesSnapshotsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesContractSnapshot>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesTrade {
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub size: Option<f64>,
    #[serde(default, rename = "sip_timestamp")]
    pub sip_timestamp: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesTradesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesTrade>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FuturesQuote {
    #[serde(default)]
    pub ask: Option<f64>,
    #[serde(default, rename = "ask_size")]
    pub ask_size: Option<f64>,
    #[serde(default)]
    pub bid: Option<f64>,
    #[serde(default, rename = "bid_size")]
    pub bid_size: Option<f64>,
    #[serde(default, rename = "sip_timestamp")]
    pub sip_timestamp: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FuturesQuotesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FuturesQuote>>,
    pub status: String,
}

impl Paged for FuturesAggregateResponse {
    type Item = FuturesAggregateBar;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for FuturesProductsResponse {
    type Item = FuturesProduct;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for FuturesContractsResponse {
    type Item = FuturesContract;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for FuturesTradesResponse {
    type Item = FuturesTrade;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for FuturesQuotesResponse {
    type Item = FuturesQuote;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for FuturesSnapshotsResponse {
    type Item = FuturesContractSnapshot;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
