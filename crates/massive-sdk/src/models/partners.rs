//! Response models for the partners asset class.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct AnalystFirm {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "url")]
    pub url: Option<String>,
    #[serde(default, rename = "logo_url")]
    pub logo_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnalystFirmResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<AnalystFirm>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct Analyst {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "firm_id")]
    pub firm_id: Option<String>,
    #[serde(default, rename = "firm_name")]
    pub firm_name: Option<String>,
    #[serde(default, rename = "title")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnalystDetailsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Analyst>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct AnalystInsight {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "analyst_id")]
    pub analyst_id: Option<String>,
    #[serde(default, rename = "analyst_name")]
    pub analyst_name: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "rating")]
    pub rating: Option<String>,
    #[serde(default, rename = "price_target")]
    pub price_target: Option<f64>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
    #[serde(default, rename = "rationale")]
    pub rationale: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnalystInsightsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<AnalystInsight>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct AnalystRating {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "analyst_id")]
    pub analyst_id: Option<String>,
    #[serde(default, rename = "firm_name")]
    pub firm_name: Option<String>,
    #[serde(default, rename = "rating_action")]
    pub rating_action: Option<String>,
    #[serde(default, rename = "previous_rating")]
    pub previous_rating: Option<String>,
    #[serde(default, rename = "new_rating")]
    pub new_rating: Option<String>,
    #[serde(default, rename = "price_target")]
    pub price_target: Option<f64>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnalystRatingsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<AnalystRating>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct BullBearCase {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "bull_case_summary")]
    pub bull_case_summary: Option<String>,
    #[serde(default, rename = "bear_case_summary")]
    pub bear_case_summary: Option<String>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BullsBearsSayResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<BullBearCase>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct ConsensusRating {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "strong_buy")]
    pub strong_buy: Option<i64>,
    #[serde(default, rename = "buy")]
    pub buy: Option<i64>,
    #[serde(default, rename = "hold")]
    pub hold: Option<i64>,
    #[serde(default, rename = "sell")]
    pub sell: Option<i64>,
    #[serde(default, rename = "strong_sell")]
    pub strong_sell: Option<i64>,
    #[serde(default, rename = "consensus")]
    pub consensus: Option<String>,
    #[serde(default, rename = "target_price_low")]
    pub target_price_low: Option<f64>,
    #[serde(default, rename = "target_price_high")]
    pub target_price_high: Option<f64>,
    #[serde(default, rename = "target_price_mean")]
    pub target_price_mean: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConsensusRatingsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<ConsensusRating>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct CorporateGuidance {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "period")]
    pub period: Option<String>,
    #[serde(default, rename = "eps_guidance_low")]
    pub eps_guidance_low: Option<f64>,
    #[serde(default, rename = "eps_guidance_high")]
    pub eps_guidance_high: Option<f64>,
    #[serde(default, rename = "eps_guidance_mean")]
    pub eps_guidance_mean: Option<f64>,
    #[serde(default, rename = "revenue_guidance_low")]
    pub revenue_guidance_low: Option<f64>,
    #[serde(default, rename = "revenue_guidance_high")]
    pub revenue_guidance_high: Option<f64>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CorporateGuidanceResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<CorporateGuidance>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EarningsEntry {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "company_name")]
    pub company_name: Option<String>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
    #[serde(default, rename = "time")]
    pub time: Option<String>,
    #[serde(default, rename = "eps_estimate")]
    pub eps_estimate: Option<f64>,
    #[serde(default, rename = "eps_actual")]
    pub eps_actual: Option<f64>,
    #[serde(default, rename = "revenue_estimate")]
    pub revenue_estimate: Option<f64>,
    #[serde(default, rename = "revenue_actual")]
    pub revenue_actual: Option<f64>,
    #[serde(default, rename = "importance")]
    pub importance: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EarningsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<EarningsEntry>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct BenzingaNewsArticle {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "author")]
    pub author: Option<String>,
    #[serde(default, rename = "title")]
    pub title: Option<String>,
    #[serde(default, rename = "body")]
    pub body: Option<String>,
    #[serde(default, rename = "url")]
    pub url: Option<String>,
    #[serde(default, rename = "tickers")]
    pub tickers: Option<Vec<String>>,
    #[serde(default, rename = "categories")]
    pub categories: Option<Vec<String>>,
    #[serde(default, rename = "created_at")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenzingaNewsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<BenzingaNewsArticle>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EtfAnalytics {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "expense_ratio")]
    pub expense_ratio: Option<f64>,
    #[serde(default, rename = "aum")]
    pub aum: Option<f64>,
    #[serde(default, rename = "ytd_return")]
    pub ytd_return: Option<f64>,
    #[serde(default, rename = "three_year_return")]
    pub three_year_return: Option<f64>,
    #[serde(default, rename = "five_year_return")]
    pub five_year_return: Option<f64>,
    #[serde(default, rename = "beta")]
    pub beta: Option<f64>,
    #[serde(default, rename = "standard_deviation")]
    pub standard_deviation: Option<f64>,
    #[serde(default, rename = "sharpe_ratio")]
    pub sharpe_ratio: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EtfAnalyticsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<EtfAnalytics>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EtfConstituent {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "weight")]
    pub weight: Option<f64>,
    #[serde(default, rename = "shares")]
    pub shares: Option<f64>,
    #[serde(default, rename = "market_value")]
    pub market_value: Option<f64>,
    #[serde(default, rename = "sector")]
    pub sector: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EtfConstituentsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<EtfConstituent>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EtfFundFlow {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
    #[serde(default, rename = "inflow")]
    pub inflow: Option<f64>,
    #[serde(default, rename = "outflow")]
    pub outflow: Option<f64>,
    #[serde(default, rename = "net_flow")]
    pub net_flow: Option<f64>,
    #[serde(default, rename = "aum")]
    pub aum: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EtfFundFlowsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<EtfFundFlow>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EtfProfile {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "issuer")]
    pub issuer: Option<String>,
    #[serde(default, rename = "description")]
    pub description: Option<String>,
    #[serde(default, rename = "inception_date")]
    pub inception_date: Option<String>,
    #[serde(default, rename = "asset_class")]
    pub asset_class: Option<String>,
    #[serde(default, rename = "primary_index")]
    pub primary_index: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EtfProfilesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<EtfProfile>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EtfTaxonomy {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "level")]
    pub level: Option<String>,
    #[serde(default, rename = "parent_id")]
    pub parent_id: Option<String>,
    #[serde(default, rename = "description")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EtfTaxonomiesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<EtfTaxonomy>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct CorporateEvent {
    #[serde(default, rename = "id")]
    pub id: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "company_name")]
    pub company_name: Option<String>,
    #[serde(default, rename = "event_type")]
    pub event_type: Option<String>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
    #[serde(default, rename = "description")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CorporateEventsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<CorporateEvent>>,
    pub status: String,
}

impl Paged for AnalystFirmResponse {
    type Item = AnalystFirm;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for AnalystDetailsResponse {
    type Item = Analyst;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for AnalystInsightsResponse {
    type Item = AnalystInsight;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for AnalystRatingsResponse {
    type Item = AnalystRating;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for BullsBearsSayResponse {
    type Item = BullBearCase;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for ConsensusRatingsResponse {
    type Item = ConsensusRating;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for CorporateGuidanceResponse {
    type Item = CorporateGuidance;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for EarningsResponse {
    type Item = EarningsEntry;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for BenzingaNewsResponse {
    type Item = BenzingaNewsArticle;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for EtfAnalyticsResponse {
    type Item = EtfAnalytics;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for EtfConstituentsResponse {
    type Item = EtfConstituent;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for EtfFundFlowsResponse {
    type Item = EtfFundFlow;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for EtfProfilesResponse {
    type Item = EtfProfile;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for EtfTaxonomiesResponse {
    type Item = EtfTaxonomy;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for CorporateEventsResponse {
    type Item = CorporateEvent;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
