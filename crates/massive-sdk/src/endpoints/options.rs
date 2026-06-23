//! Endpoint methods for the options asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::common::AggregateResponse;
use crate::models::options::{
    AllContractsResponse, OptionChainResponse, OptionContractSnapshotResponse, OptionsContract,
    OptionsContractResponse,
};
use crate::models::stocks::{
    ConditionCodesResponse, DailyTickerSummaryResponse, EmaResponse, ExchangesResponse,
    LastTradeResponse, MacdResponse, MarketHolidaysResponse, MarketStatusResponse, QuotesResponse,
    RsiResponse, SmaResponse, TradesResponse, UnifiedSnapshotResponse,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct OptionsClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> OptionsClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn contract(&self, options_ticker: &str) -> Result<OptionsContract, MassiveError> {
        let body: OptionsContractResponse = self
            .inner
            .get_json(&format!("/v3/reference/options/contracts/{options_ticker}"))
            .await?;
        Ok(body.results)
    }

    pub async fn all_contracts(
        &self,
        underlying: Option<&str>,
        expiration_date: Option<&str>,
        contract_type: Option<&str>,
    ) -> Result<Vec<crate::models::options::OptionContractSummary>, MassiveError> {
        let q = Query::new()
            .add_opt("underlying_ticker", underlying)
            .add_opt("expiration_date", expiration_date)
            .add_opt("contract_type", contract_type)
            .add("limit", "1000");

        let first_url = format!(
            "/v3/reference/options/contracts?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<AllContractsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    /// Aggregate bars for an options contract over a date range.
    ///
    /// **Note (F33):** returns a single page capped at 5000 bars; ranges
    /// longer than that silently omit the overflow. Use
    /// [`OptionsClient::aggregates_all`] to follow `next_url` across all pages.
    pub async fn aggregates(
        &self,
        options_ticker: &str,
        multiplier: u32,
        timespan: &str,
        from: &str,
        to: &str,
    ) -> Result<AggregateResponse, MassiveError> {
        let path =
            format!("/v2/aggs/ticker/{options_ticker}/range/{multiplier}/{timespan}/{from}/{to}");
        let query = Query::new()
            .add("adjusted", "true")
            .add("sort", "asc")
            .add("limit", "5000");
        let request = self.inner.get(&path).query(&query.pairs());
        self.inner.execute(request).await
    }

    /// Aggregate bars for an options contract, paginating across **all** pages.
    pub async fn aggregates_all(
        &self,
        options_ticker: &str,
        multiplier: u32,
        timespan: &str,
        from: &str,
        to: &str,
    ) -> Result<Vec<crate::models::common::AggregateBar>, MassiveError> {
        let path =
            format!("/v2/aggs/ticker/{options_ticker}/range/{multiplier}/{timespan}/{from}/{to}");
        let query = Query::new()
            .add("adjusted", "true")
            .add("sort", "asc")
            .add("limit", "5000");
        let first_url = format!("{path}?{}", Query::encode_pairs(query.pairs()));
        Pager::<AggregateResponse>::new(self.inner, first_url)
            .collect()
            .await
    }

    pub async fn previous_day(
        &self,
        options_ticker: &str,
    ) -> Result<AggregateResponse, MassiveError> {
        let path = format!("/v2/aggs/ticker/{options_ticker}/prev");
        let query = Query::new().add("adjusted", "true");
        let request = self.inner.get(&path).query(&query.pairs());
        self.inner.execute(request).await
    }

    pub async fn daily_ticker_summary(
        &self,
        options_ticker: &str,
        date: &str,
    ) -> Result<DailyTickerSummaryResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/open-close/options/{options_ticker}/{date}"))
            .await
    }

    pub async fn exchanges(&self) -> Result<ExchangesResponse, MassiveError> {
        self.inner.get_json("/v3/reference/options/exchanges").await
    }

    pub async fn market_holidays(&self) -> Result<MarketHolidaysResponse, MassiveError> {
        self.inner
            .get_json("/v3/reference/market-holidays?asset_class=options")
            .await
    }

    pub async fn market_status(&self) -> Result<MarketStatusResponse, MassiveError> {
        self.inner
            .get_json("/v1/marketstatus/now?asset_class=options")
            .await
    }

    pub async fn condition_codes(&self) -> Result<ConditionCodesResponse, MassiveError> {
        self.inner
            .get_json("/v3/reference/conditions?asset_class=options")
            .await
    }

    /// Snapshot for a single options contract.
    ///
    /// Hits `GET /v3/snapshot/options/{underlying_asset}/{option_contract}`
    /// — both the underlying ticker (e.g. `AAPL`) and the full options
    /// contract ticker (e.g. `O:AAPL240621C00150000`) are path params.
    pub async fn contract_snapshot(
        &self,
        underlying_asset: &str,
        option_contract: &str,
    ) -> Result<OptionContractSnapshotResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v3/snapshot/options/{underlying_asset}/{option_contract}"
            ))
            .await
    }

    /// Snapshot of the full options chain for an underlying asset.
    ///
    /// Hits `GET /v3/snapshot/options/{underlying_asset}`. All filter
    /// params are optional and forwarded as query params when provided.
    #[allow(clippy::too_many_arguments)]
    pub async fn chain(
        &self,
        underlying_asset: &str,
        strike_price: Option<f64>,
        strike_price_gte: Option<f64>,
        strike_price_lte: Option<f64>,
        expiration_date: Option<&str>,
        expiration_date_gte: Option<&str>,
        expiration_date_lte: Option<&str>,
        contract_type: Option<&str>,
        order: Option<&str>,
        limit: Option<u32>,
        sort: Option<&str>,
    ) -> Result<OptionChainResponse, MassiveError> {
        let q = Query::new()
            .add_opt("strike_price", strike_price)
            .add_opt("strike_price.gte", strike_price_gte)
            .add_opt("strike_price.lte", strike_price_lte)
            .add_opt("expiration_date", expiration_date)
            .add_opt("expiration_date.gte", expiration_date_gte)
            .add_opt("expiration_date.lte", expiration_date_lte)
            .add_opt("contract_type", contract_type)
            .add_opt("order", order)
            .add_opt("limit", limit)
            .add_opt("sort", sort);

        let url = if q.is_empty() {
            format!("/v3/snapshot/options/{underlying_asset}")
        } else {
            format!(
                "/v3/snapshot/options/{underlying_asset}?{}",
                Query::encode_pairs(q.pairs())
            )
        };
        self.inner.get_json(&url).await
    }

    pub async fn unified_snapshot(
        &self,
        tickers: &[&str],
    ) -> Result<UnifiedSnapshotResponse, MassiveError> {
        let q = Query::new().add("tickers.any_of", tickers.join(","));
        let response = self
            .inner
            .get("/v3/snapshot")
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn sma(
        &self,
        ticker: &str,
        timespan: &str,
        window: u32,
        series_type: &str,
        from: &str,
        to: &str,
    ) -> Result<SmaResponse, MassiveError> {
        let q = Query::new()
            .add("timespan", timespan)
            .add("window", window.to_string())
            .add("series_type", series_type)
            .add("from", from)
            .add("to", to)
            .add("limit", "5000");
        let response = self
            .inner
            .get(&format!("/v1/indicators/sma/{ticker}"))
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn ema(
        &self,
        ticker: &str,
        timespan: &str,
        window: u32,
        series_type: &str,
        from: &str,
        to: &str,
    ) -> Result<EmaResponse, MassiveError> {
        let q = Query::new()
            .add("timespan", timespan)
            .add("window", window.to_string())
            .add("series_type", series_type)
            .add("from", from)
            .add("to", to)
            .add("limit", "5000");
        let response = self
            .inner
            .get(&format!("/v1/indicators/ema/{ticker}"))
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn rsi(
        &self,
        ticker: &str,
        timespan: &str,
        window: u32,
        series_type: &str,
        from: &str,
        to: &str,
    ) -> Result<RsiResponse, MassiveError> {
        let q = Query::new()
            .add("timespan", timespan)
            .add("window", window.to_string())
            .add("series_type", series_type)
            .add("from", from)
            .add("to", to)
            .add("limit", "5000");
        let response = self
            .inner
            .get(&format!("/v1/indicators/rsi/{ticker}"))
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn macd(
        &self,
        ticker: &str,
        timespan: &str,
        series_type: &str,
        from: &str,
        to: &str,
    ) -> Result<MacdResponse, MassiveError> {
        let q = Query::new()
            .add("timespan", timespan)
            .add("series_type", series_type)
            .add("from", from)
            .add("to", to)
            .add("limit", "5000");
        let response = self
            .inner
            .get(&format!("/v1/indicators/macd/{ticker}"))
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn last_trade(&self, ticker: &str) -> Result<LastTradeResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/last/trade/options/{ticker}"))
            .await
    }

    pub async fn quotes(
        &self,
        options_ticker: &str,
        timestamp_gte: Option<&str>,
        timestamp_lte: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::stocks::Quote>, MassiveError> {
        let q = Query::new()
            .add_opt("timestamp.gte", timestamp_gte)
            .add_opt("timestamp.lte", timestamp_lte)
            .add_opt_or("limit", limit, 5000);
        let first_url = format!(
            "/v3/quotes/options/{options_ticker}?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<QuotesResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn trades(
        &self,
        options_ticker: &str,
        timestamp_gte: Option<&str>,
        timestamp_lte: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::stocks::Trade>, MassiveError> {
        let q = Query::new()
            .add_opt("timestamp.gte", timestamp_gte)
            .add_opt("timestamp.lte", timestamp_lte)
            .add_opt_or("limit", limit, 5000);
        let first_url = format!(
            "/v3/trades/options/{options_ticker}?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<TradesResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
