//! Response models for the economy asset class.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Inflation {
    pub cpi: Option<f64>,
    #[serde(rename = "cpi_core")]
    pub cpi_core: Option<f64>,
    #[serde(rename = "cpi_year_over_year")]
    pub cpi_year_over_year: Option<f64>,
    pub date: String,
    pub pce: Option<f64>,
    #[serde(rename = "pce_core")]
    pub pce_core: Option<f64>,
    #[serde(rename = "pce_spending")]
    pub pce_spending: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InflationResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Inflation>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct InflationExpectation {
    pub date: Option<String>,
    #[serde(rename = "expectation")]
    pub expectation: Option<f64>,
    #[serde(rename = "survey")]
    pub survey: Option<String>,
    #[serde(rename = "measure")]
    pub measure: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InflationExpectationsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<InflationExpectation>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct LaborMarketEntry {
    pub date: Option<String>,
    #[serde(rename = "unemployment_rate")]
    pub unemployment_rate: Option<f64>,
    #[serde(rename = "labor_force_participation_rate")]
    pub labor_force_participation_rate: Option<f64>,
    #[serde(rename = "avg_hourly_earnings")]
    pub avg_hourly_earnings: Option<f64>,
    #[serde(rename = "job_openings")]
    pub job_openings: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LaborMarketResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<LaborMarketEntry>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TreasuryYield {
    pub date: Option<String>,
    #[serde(rename = "maturity")]
    pub maturity: Option<String>,
    #[serde(rename = "yield_percent")]
    pub yield_percent: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TreasuryYieldsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<TreasuryYield>>,
    pub status: String,
}

impl Paged for InflationResponse {
    type Item = Inflation;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for InflationExpectationsResponse {
    type Item = InflationExpectation;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for LaborMarketResponse {
    type Item = LaborMarketEntry;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for TreasuryYieldsResponse {
    type Item = TreasuryYield;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
