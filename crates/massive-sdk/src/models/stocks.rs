//! Response models for the stocks asset class.

use crate::pager::Paged;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Address {
    pub address1: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Branding {
    pub icon_url: Option<String>,
    pub logo_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerDetails {
    pub ticker: String,
    pub name: Option<String>,
    pub market: Option<String>,
    pub locale: Option<String>,
    pub active: Option<bool>,
    pub address: Option<Address>,
    pub branding: Option<Branding>,
    pub cik: Option<String>,
    pub composite_figi: Option<String>,
    pub currency_name: Option<String>,
    pub delisted_utc: Option<String>,
    pub description: Option<String>,
    pub homepage_url: Option<String>,
    pub list_date: Option<String>,
    pub market_cap: Option<f64>,
    pub phone_number: Option<String>,
    pub primary_exchange: Option<String>,
    pub round_lot: Option<f64>,
    pub share_class_figi: Option<String>,
    pub share_class_shares_outstanding: Option<f64>,
    pub sic_code: Option<String>,
    pub sic_description: Option<String>,
    pub ticker_root: Option<String>,
    pub ticker_suffix: Option<String>,
    pub total_employees: Option<u64>,
    pub r#type: Option<String>,
    pub weighted_shares_outstanding: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: TickerDetails,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerSummary {
    pub active: Option<bool>,
    pub base_currency_name: Option<String>,
    pub base_currency_symbol: Option<String>,
    pub cik: Option<String>,
    pub composite_figi: Option<String>,
    pub currency_name: Option<String>,
    pub currency_symbol: Option<String>,
    pub delisted_utc: Option<String>,
    pub last_updated_utc: Option<String>,
    pub locale: Option<String>,
    pub market: Option<String>,
    pub name: Option<String>,
    pub primary_exchange: Option<String>,
    pub share_class_figi: Option<String>,
    pub ticker: String,
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickersResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<TickerSummary>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Exchange {
    pub id: i64,
    pub r#type: String,
    pub market: String,
    pub name: String,
    pub code: Option<String>,
    #[serde(rename = "operating_mic")]
    pub operating_mic: Option<String>,
    #[serde(rename = "participant_id")]
    pub participant_id: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExchangesResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Exchange>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarketHoliday {
    pub date: String,
    pub name: String,
    pub status: String,
    pub open: Option<String>,
    pub close: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarketHolidaysResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<MarketHoliday>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct MarketStatus {
    pub market: String,
    #[serde(rename = "server_time")]
    pub server_time: Option<String>,
    #[serde(default)]
    pub exchanges: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub currencies: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarketStatusResponse {
    pub request_id: Option<String>,
    pub results: Option<MarketStatus>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConditionCode {
    pub id: i64,
    #[serde(rename = "asset_class")]
    pub asset_class: Option<String>,
    pub r#type: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub legacy: Option<bool>,
    #[serde(rename = "sip_mapping")]
    pub sip_mapping: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConditionCodesResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<ConditionCode>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DailyMarketSummaryBar {
    #[serde(rename = "T")]
    pub ticker: String,
    #[serde(rename = "c")]
    pub close: Option<f64>,
    #[serde(rename = "h")]
    pub high: Option<f64>,
    #[serde(rename = "l")]
    pub low: Option<f64>,
    #[serde(rename = "o")]
    pub open: Option<f64>,
    #[serde(rename = "v")]
    pub volume: Option<f64>,
    #[serde(rename = "vw")]
    pub vwap: Option<f64>,
    #[serde(rename = "t")]
    pub timestamp: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DailyMarketSummaryResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<DailyMarketSummaryBar>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DailyTickerSummary {
    pub symbol: String,
    pub date: String,
    pub open: Option<f64>,
    pub close: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub volume: Option<f64>,
    #[serde(rename = "afterHours")]
    pub after_hours: Option<f64>,
    #[serde(rename = "preMarket")]
    pub pre_market: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DailyTickerSummaryResponse {
    pub request_id: Option<String>,
    pub results: DailyTickerSummary,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Dividend {
    pub id: Option<String>,
    pub ticker: Option<String>,
    #[serde(rename = "declaration_date")]
    pub declaration_date: Option<String>,
    #[serde(rename = "ex_dividend_date")]
    pub ex_dividend_date: Option<String>,
    #[serde(rename = "record_date")]
    pub record_date: Option<String>,
    #[serde(rename = "pay_date")]
    pub pay_date: Option<String>,
    pub frequency: Option<i64>,
    pub amount: Option<f64>,
    #[serde(rename = "dividend_type")]
    pub dividend_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DividendsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Dividend>>,
    pub status: String,
}

/// Non-deprecated dividend record from `/stocks/v1/dividends`.
///
/// Replaces the legacy [`Dividend`] shape (which used `amount` and
/// `dividend_type`); the upstream API now returns `cash_amount`,
/// `currency`, `distribution_type`, `historical_adjustment_factor`, and
/// `split_adjusted_cash_amount`.
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct DividendV2 {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "cash_amount")]
    pub cash_amount: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default, rename = "declaration_date")]
    pub declaration_date: Option<String>,
    #[serde(default, rename = "distribution_type")]
    pub distribution_type: Option<String>,
    #[serde(default, rename = "ex_dividend_date")]
    pub ex_dividend_date: Option<String>,
    #[serde(default)]
    pub frequency: Option<i64>,
    #[serde(default, rename = "historical_adjustment_factor")]
    pub historical_adjustment_factor: Option<f64>,
    #[serde(default, rename = "pay_date")]
    pub pay_date: Option<String>,
    #[serde(default, rename = "record_date")]
    pub record_date: Option<String>,
    #[serde(default, rename = "split_adjusted_cash_amount")]
    pub split_adjusted_cash_amount: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DividendsV2Response {
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<DividendV2>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StockSplit {
    pub id: Option<String>,
    pub ticker: Option<String>,
    #[serde(rename = "execution_date")]
    pub execution_date: Option<String>,
    #[serde(rename = "split_from")]
    pub split_from: Option<f64>,
    #[serde(rename = "split_to")]
    pub split_to: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SplitsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<StockSplit>>,
    pub status: String,
}

/// Non-deprecated stock split from `/stocks/v1/splits`.
///
/// Adds `adjustment_type` and `historical_adjustment_factor` over the
/// legacy [`StockSplit`] shape.
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct StockSplitV2 {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "adjustment_type")]
    pub adjustment_type: Option<String>,
    #[serde(default, rename = "execution_date")]
    pub execution_date: Option<String>,
    #[serde(default, rename = "historical_adjustment_factor")]
    pub historical_adjustment_factor: Option<f64>,
    #[serde(default, rename = "split_from")]
    pub split_from: Option<f64>,
    #[serde(default, rename = "split_to")]
    pub split_to: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SplitsV2Response {
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<StockSplitV2>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerChange {
    pub id: Option<String>,
    pub ticker: Option<String>,
    pub name: Option<String>,
    pub r#type: Option<String>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerEventsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<TickerChange>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Ipo {
    pub id: Option<String>,
    pub ticker: Option<String>,
    #[serde(rename = "issuer_name")]
    pub issuer_name: Option<String>,
    #[serde(rename = "listing_date")]
    pub listing_date: Option<String>,
    #[serde(rename = "ipo_status")]
    pub ipo_status: Option<String>,
    #[serde(rename = "shares_outstanding")]
    pub shares_outstanding: Option<f64>,
    #[serde(rename = "price_range_low")]
    pub price_range_low: Option<f64>,
    #[serde(rename = "price_range_high")]
    pub price_range_high: Option<f64>,
    #[serde(rename = "offer_price")]
    pub offer_price: Option<f64>,
    pub currency: Option<String>,
    pub exchange: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IposResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Ipo>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerType {
    pub code: Option<String>,
    pub description: Option<String>,
    pub asset_class: Option<String>,
    pub locale: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerTypesResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<TickerType>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RelatedTicker {
    pub ticker: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RelatedTickersResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<RelatedTicker>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct BalanceSheet {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub period: Option<String>,
    #[serde(default, rename = "calendar_date")]
    pub calendar_date: Option<String>,
    #[serde(default, rename = "fiscal_year")]
    pub fiscal_year: Option<String>,
    #[serde(default, rename = "fiscal_period")]
    pub fiscal_period: Option<String>,
    #[serde(default, rename = "total_assets")]
    pub total_assets: Option<f64>,
    #[serde(default, rename = "total_liabilities")]
    pub total_liabilities: Option<f64>,
    #[serde(default, rename = "total_equity")]
    pub total_equity: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BalanceSheetsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<BalanceSheet>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct CashFlowStatement {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub period: Option<String>,
    #[serde(default, rename = "calendar_date")]
    pub calendar_date: Option<String>,
    #[serde(default, rename = "fiscal_year")]
    pub fiscal_year: Option<String>,
    #[serde(default, rename = "fiscal_period")]
    pub fiscal_period: Option<String>,
    #[serde(default, rename = "net_cash_flow")]
    pub net_cash_flow: Option<f64>,
    #[serde(default, rename = "net_cash_flow_from_operating_activities")]
    pub net_cash_flow_from_operating_activities: Option<f64>,
    #[serde(default, rename = "net_cash_flow_from_investing_activities")]
    pub net_cash_flow_from_investing_activities: Option<f64>,
    #[serde(default, rename = "net_cash_flow_from_financing_activities")]
    pub net_cash_flow_from_financing_activities: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CashFlowStatementsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<CashFlowStatement>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct IncomeStatement {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub period: Option<String>,
    #[serde(default, rename = "calendar_date")]
    pub calendar_date: Option<String>,
    #[serde(default, rename = "fiscal_year")]
    pub fiscal_year: Option<String>,
    #[serde(default, rename = "fiscal_period")]
    pub fiscal_period: Option<String>,
    #[serde(default)]
    pub revenues: Option<f64>,
    #[serde(default, rename = "gross_profit")]
    pub gross_profit: Option<f64>,
    #[serde(default, rename = "operating_income_loss")]
    pub operating_income_loss: Option<f64>,
    #[serde(default, rename = "net_income_loss")]
    pub net_income_loss: Option<f64>,
    #[serde(default, rename = "basic_earnings_per_share")]
    pub basic_earnings_per_share: Option<f64>,
    #[serde(default, rename = "diluted_earnings_per_share")]
    pub diluted_earnings_per_share: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IncomeStatementsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<IncomeStatement>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct FinancialRatio {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default, rename = "calendar_date")]
    pub calendar_date: Option<String>,
    #[serde(default, rename = "fiscal_year")]
    pub fiscal_year: Option<String>,
    #[serde(default, rename = "fiscal_period")]
    pub fiscal_period: Option<String>,
    #[serde(default, rename = "price_to_earnings")]
    pub price_to_earnings: Option<f64>,
    #[serde(default, rename = "price_to_book")]
    pub price_to_book: Option<f64>,
    #[serde(default, rename = "price_to_sales")]
    pub price_to_sales: Option<f64>,
    #[serde(default, rename = "price_to_cash_flow")]
    pub price_to_cash_flow: Option<f64>,
    #[serde(default, rename = "debt_to_equity")]
    pub debt_to_equity: Option<f64>,
    #[serde(default, rename = "current_ratio")]
    pub current_ratio: Option<f64>,
    #[serde(default, rename = "return_on_equity")]
    pub return_on_equity: Option<f64>,
    #[serde(default, rename = "return_on_assets")]
    pub return_on_assets: Option<f64>,
    #[serde(default, rename = "dividend_yield")]
    pub dividend_yield: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RatiosResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<FinancialRatio>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct Float {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "free_float")]
    pub free_float: Option<f64>,
    #[serde(default, rename = "free_float_percent")]
    pub free_float_percent: Option<f64>,
    #[serde(default, rename = "shares_outstanding")]
    pub shares_outstanding: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FloatResponse {
    pub request_id: Option<String>,
    pub results: Option<Float>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct ShortInterest {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "settlement_date")]
    pub settlement_date: Option<String>,
    #[serde(default, rename = "short_interest")]
    pub short_interest: Option<f64>,
    #[serde(default, rename = "avg_daily_volume")]
    pub avg_daily_volume: Option<f64>,
    #[serde(default, rename = "days_to_cover")]
    pub days_to_cover: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ShortInterestResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<ShortInterest>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct ShortVolume {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "date")]
    pub date: Option<String>,
    #[serde(default, rename = "short_volume")]
    pub short_volume: Option<f64>,
    #[serde(default, rename = "total_volume")]
    pub total_volume: Option<f64>,
    #[serde(default, rename = "short_volume_percent")]
    pub short_volume_percent: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ShortVolumeResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<ShortVolume>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct SecEdgarIndexEntry {
    #[serde(default, rename = "accession_number")]
    pub accession_number: Option<String>,
    #[serde(default, rename = "form_type")]
    pub form_type: Option<String>,
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "cik")]
    pub cik: Option<String>,
    #[serde(default, rename = "issuer_name")]
    pub issuer_name: Option<String>,
    #[serde(default, rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(default, rename = "accepted_date")]
    pub accepted_date: Option<String>,
    #[serde(default, rename = "report_url")]
    pub report_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecEdgarIndexResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<SecEdgarIndexEntry>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TenKSection {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(default, rename = "section_type")]
    pub section_type: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TenKSectionsResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<TenKSection>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EightKText {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(default, rename = "item_number")]
    pub item_number: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EightKTextResponse {
    pub request_id: Option<String>,
    pub results: Option<EightKText>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct InsiderFiling {
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
    #[serde(default, rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(default, rename = "form_type")]
    pub form_type: Option<String>,
    #[serde(default, rename = "insider_name")]
    pub insider_name: Option<String>,
    #[serde(default, rename = "insider_title")]
    pub insider_title: Option<String>,
    #[serde(default, rename = "transaction_date")]
    pub transaction_date: Option<String>,
    #[serde(default, rename = "transaction_code")]
    pub transaction_code: Option<String>,
    #[serde(default, rename = "shares")]
    pub shares: Option<f64>,
    #[serde(default, rename = "price_per_share")]
    pub price_per_share: Option<f64>,
    #[serde(default, rename = "shares_owned_after")]
    pub shares_owned_after: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Form3Response {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<InsiderFiling>>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Form4Response {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<InsiderFiling>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct ThirteenFFiling {
    #[serde(default, rename = "cik")]
    pub cik: Option<String>,
    #[serde(default, rename = "filer_name")]
    pub filer_name: Option<String>,
    #[serde(default, rename = "report_period")]
    pub report_period: Option<String>,
    #[serde(default, rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(default, rename = "form_type")]
    pub form_type: Option<String>,
    #[serde(default, rename = "holdings_count")]
    pub holdings_count: Option<i64>,
    #[serde(default, rename = "total_value")]
    pub total_value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ThirteenFFilingsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<ThirteenFFiling>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct RiskFactor {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(default, rename = "category")]
    pub category: Option<String>,
    #[serde(default, rename = "subcategory")]
    pub subcategory: Option<String>,
    #[serde(default, rename = "severity")]
    pub severity: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RiskFactorsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<RiskFactor>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct RiskCategory {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "parent_id")]
    pub parent_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RiskCategoriesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<RiskCategory>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct NewsArticle {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub publisher: Option<NewsPublisher>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default, rename = "published_utc")]
    pub published_utc: Option<String>,
    #[serde(default, rename = "article_url")]
    pub article_url: Option<String>,
    #[serde(default)]
    pub tickers: Option<Vec<String>>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub keywords: Option<Vec<String>>,
    #[serde(default, rename = "image_url")]
    pub image_url: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default, rename = "insights")]
    pub insights: Option<Vec<NewsInsight>>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct NewsPublisher {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "homepage_url")]
    pub homepage_url: Option<String>,
    #[serde(default, rename = "logo_url")]
    pub logo_url: Option<String>,
    #[serde(default, rename = "favicon_url")]
    pub favicon_url: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct NewsInsight {
    #[serde(default)]
    pub sentiment: Option<String>,
    #[serde(default)]
    pub reasoning: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewsResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<NewsArticle>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TickerDay {
    #[serde(default)]
    pub change: Option<f64>,
    #[serde(default, rename = "change_percent")]
    pub change_percent: Option<f64>,
    #[serde(default)]
    pub close: Option<f64>,
    #[serde(default)]
    pub high: Option<f64>,
    #[serde(default, rename = "last_updated")]
    pub last_updated: Option<i64>,
    #[serde(default)]
    pub low: Option<f64>,
    #[serde(default)]
    pub open: Option<f64>,
    #[serde(default, rename = "previous_close")]
    pub previous_close: Option<f64>,
    #[serde(default)]
    pub volume: Option<f64>,
    #[serde(default)]
    pub vwap: Option<f64>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TickerLastQuote {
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
    #[serde(default)]
    pub midpoint: Option<f64>,
    #[serde(default)]
    pub timeframe: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TickerLastTrade {
    #[serde(default)]
    pub conditions: Option<Vec<i64>>,
    #[serde(default, rename = "exchange")]
    pub exchange: Option<i64>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default, rename = "sip_timestamp")]
    pub sip_timestamp: Option<i64>,
    #[serde(default)]
    pub size: Option<f64>,
    #[serde(default)]
    pub timeframe: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TickerSnapshot {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub day: Option<TickerDay>,
    #[serde(default, rename = "last_quote")]
    pub last_quote: Option<TickerLastQuote>,
    #[serde(default, rename = "last_trade")]
    pub last_trade: Option<TickerLastTrade>,
    #[serde(default, rename = "prev_day")]
    pub prev_day: Option<TickerDay>,
    #[serde(default)]
    pub fmv: Option<f64>,
    #[serde(default, rename = "fmv_last_updated")]
    pub fmv_last_updated: Option<i64>,
    #[serde(default, rename = "todays_change")]
    pub todays_change: Option<f64>,
    #[serde(default, rename = "todays_change_percent")]
    pub todays_change_percent: Option<f64>,
    #[serde(default, rename = "updated")]
    pub updated: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerSnapshotResponse {
    pub request_id: Option<String>,
    pub results: Option<TickerSnapshot>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FullMarketSnapshotResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<Vec<TickerSnapshot>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct TickerMover {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default, rename = "todays_change")]
    pub todays_change: Option<f64>,
    #[serde(default, rename = "todays_change_percent")]
    pub todays_change_percent: Option<f64>,
    #[serde(default)]
    pub volume: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TopMarketMoversResponse {
    pub request_id: Option<String>,
    pub results: Option<Vec<TickerMover>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct UnifiedSnapshotEntry {
    #[serde(default)]
    pub ticker: Option<String>,
    #[serde(default, rename = "asset_class")]
    pub asset_class: Option<String>,
    #[serde(default)]
    pub market: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UnifiedSnapshotResponse {
    pub request_id: Option<String>,
    pub results: Option<Vec<UnifiedSnapshotEntry>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct SmaValue {
    #[serde(default)]
    pub timestamp: Option<i64>,
    #[serde(default)]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SmaResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<SmaResult>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct SmaResult {
    #[serde(default)]
    pub underlying: Option<UnderlyingRef>,
    #[serde(default)]
    pub values: Vec<SmaValue>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EmaValue {
    #[serde(default)]
    pub timestamp: Option<i64>,
    #[serde(default)]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EmaResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<EmaResult>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct EmaResult {
    #[serde(default)]
    pub underlying: Option<UnderlyingRef>,
    #[serde(default)]
    pub values: Vec<EmaValue>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct RsiValue {
    #[serde(default)]
    pub timestamp: Option<i64>,
    #[serde(default)]
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RsiResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<RsiResult>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct RsiResult {
    #[serde(default)]
    pub underlying: Option<UnderlyingRef>,
    #[serde(default)]
    pub values: Vec<RsiValue>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct MacdValue {
    #[serde(default)]
    pub timestamp: Option<i64>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub signal: Option<f64>,
    #[serde(default)]
    pub histogram: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MacdResponse {
    pub count: Option<i64>,
    pub request_id: Option<String>,
    pub results: Option<MacdResult>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct MacdResult {
    #[serde(default)]
    pub underlying: Option<UnderlyingRef>,
    #[serde(default)]
    pub values: Vec<MacdValue>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct UnderlyingRef {
    #[serde(default, rename = "url")]
    pub url: Option<String>,
    #[serde(default, rename = "ticker")]
    pub ticker: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct LastTrade {
    #[serde(default, rename = "T")]
    pub ticker: Option<String>,
    #[serde(default)]
    pub c: Option<Vec<i64>>,
    #[serde(default)]
    pub f: Option<i64>,
    #[serde(default, rename = "i")]
    pub trade_id: Option<String>,
    #[serde(default)]
    pub p: Option<f64>,
    #[serde(default)]
    pub q: Option<f64>,
    #[serde(default, rename = "r")]
    pub trf: Option<i64>,
    #[serde(default)]
    pub s: Option<f64>,
    #[serde(default, rename = "t")]
    pub sip_timestamp: Option<i64>,
    #[serde(default)]
    pub x: Option<i64>,
    #[serde(default)]
    pub y: Option<i64>,
    #[serde(default)]
    pub z: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LastTradeResponse {
    pub request_id: Option<String>,
    pub results: Option<LastTrade>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct LastQuote {
    #[serde(default, rename = "T")]
    pub ticker: Option<String>,
    #[serde(default, rename = "P")]
    pub ask_price: Option<f64>,
    #[serde(default, rename = "S")]
    pub ask_size: Option<f64>,
    #[serde(default, rename = "p")]
    pub bid_price: Option<f64>,
    #[serde(default, rename = "s")]
    pub bid_size: Option<f64>,
    #[serde(default, rename = "f")]
    pub trf_timestamp: Option<i64>,
    #[serde(default, rename = "t")]
    pub sip_timestamp: Option<i64>,
    #[serde(default, rename = "x")]
    pub ask_exchange: Option<i64>,
    #[serde(default, rename = "y")]
    pub bid_exchange: Option<i64>,
    #[serde(default, rename = "z")]
    pub condition: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LastQuoteResponse {
    pub request_id: Option<String>,
    pub results: Option<LastQuote>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct Trade {
    #[serde(default, rename = "T")]
    pub ticker: Option<String>,
    #[serde(default)]
    pub c: Option<Vec<i64>>,
    #[serde(default)]
    pub f: Option<i64>,
    #[serde(default, rename = "i")]
    pub trade_id: Option<String>,
    #[serde(default)]
    pub p: Option<f64>,
    #[serde(default)]
    pub q: Option<f64>,
    #[serde(default, rename = "r")]
    pub trf: Option<i64>,
    #[serde(default)]
    pub s: Option<f64>,
    #[serde(default, rename = "t")]
    pub sip_timestamp: Option<i64>,
    #[serde(default)]
    pub x: Option<i64>,
    #[serde(default)]
    pub y: Option<i64>,
    #[serde(default)]
    pub z: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TradesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Trade>>,
    pub status: String,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct Quote {
    #[serde(default, rename = "T")]
    pub ticker: Option<String>,
    #[serde(default, rename = "P")]
    pub ask_price: Option<f64>,
    #[serde(default, rename = "S")]
    pub ask_size: Option<f64>,
    #[serde(default, rename = "p")]
    pub bid_price: Option<f64>,
    #[serde(default, rename = "s")]
    pub bid_size: Option<f64>,
    #[serde(default, rename = "f")]
    pub trf_timestamp: Option<i64>,
    #[serde(default, rename = "t")]
    pub sip_timestamp: Option<i64>,
    #[serde(default, rename = "x")]
    pub ask_exchange: Option<i64>,
    #[serde(default, rename = "y")]
    pub bid_exchange: Option<i64>,
    #[serde(default, rename = "z")]
    pub condition: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QuotesResponse {
    pub count: Option<i64>,
    pub next_url: Option<String>,
    pub request_id: Option<String>,
    pub results: Option<Vec<Quote>>,
    pub status: String,
}

impl Paged for TickersResponse {
    type Item = TickerSummary;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for DividendsResponse {
    type Item = Dividend;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for SplitsResponse {
    type Item = StockSplit;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for DividendsV2Response {
    type Item = DividendV2;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for SplitsV2Response {
    type Item = StockSplitV2;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for TickerEventsResponse {
    type Item = TickerChange;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for IposResponse {
    type Item = Ipo;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for BalanceSheetsResponse {
    type Item = BalanceSheet;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for CashFlowStatementsResponse {
    type Item = CashFlowStatement;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for IncomeStatementsResponse {
    type Item = IncomeStatement;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for RatiosResponse {
    type Item = FinancialRatio;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for ShortInterestResponse {
    type Item = ShortInterest;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for ShortVolumeResponse {
    type Item = ShortVolume;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for SecEdgarIndexResponse {
    type Item = SecEdgarIndexEntry;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for Form3Response {
    type Item = InsiderFiling;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for Form4Response {
    type Item = InsiderFiling;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for ThirteenFFilingsResponse {
    type Item = ThirteenFFiling;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for RiskFactorsResponse {
    type Item = RiskFactor;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for RiskCategoriesResponse {
    type Item = RiskCategory;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for NewsResponse {
    type Item = NewsArticle;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for TradesResponse {
    type Item = Trade;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}

impl Paged for QuotesResponse {
    type Item = Quote;
    fn next_url(&self) -> Option<&str> {
        self.next_url.as_deref()
    }
    fn into_items(self) -> Vec<Self::Item> {
        self.results.unwrap_or_default()
    }
}
