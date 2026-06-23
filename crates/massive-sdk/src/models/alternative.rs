//! Response models for the alternative asset class.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct MerchantAggregate {
    #[serde(default, rename = "merchant_id")]
    pub merchant_id: Option<String>,
    #[serde(default, rename = "merchant_name")]
    pub merchant_name: Option<String>,
    #[serde(default, rename = "parent_company")]
    pub parent_company: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "sector")]
    pub sector: Option<String>,
    #[serde(default, rename = "industry")]
    pub industry: Option<String>,
    #[serde(default, rename = "country")]
    pub country: Option<String>,
    #[serde(default, rename = "period")]
    pub period: Option<String>,
    #[serde(default, rename = "spend_amount")]
    pub spend_amount: Option<f64>,
    #[serde(default, rename = "transaction_count")]
    pub transaction_count: Option<i64>,
    #[serde(default, rename = "spend_change_percent")]
    pub spend_change_percent: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MerchantAggregatesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<MerchantAggregate>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct MerchantNode {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "sector")]
    pub sector: Option<String>,
    #[serde(default, rename = "industry")]
    pub industry: Option<String>,
    #[serde(default, rename = "parent_id")]
    pub parent_id: Option<String>,
    #[serde(default, rename = "level")]
    pub level: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MerchantHierarchyResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<MerchantNode>>,
    pub status: String,
}

impl Paged for MerchantAggregatesResponse {
    type Item = MerchantAggregate;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for MerchantHierarchyResponse {
    type Item = MerchantNode;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
