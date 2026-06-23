//! Endpoint methods for the crypto asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::common::AggregateResponse;
use crate::models::stocks::{
    ConditionCodesResponse, DailyMarketSummaryResponse, DailyTickerSummaryResponse, EmaResponse,
    ExchangesResponse, FullMarketSnapshotResponse, LastQuoteResponse, LastTradeResponse,
    MacdResponse, MarketHolidaysResponse, MarketStatusResponse, QuotesResponse, RsiResponse,
    SmaResponse, TickerDetails, TickerResponse, TickerSnapshotResponse, TickersResponse,
    TopMarketMoversResponse, TradesResponse, UnifiedSnapshotResponse,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct CryptoClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> CryptoClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn ticker(&self, symbol: &str) -> Result<TickerDetails, MassiveError> {
        let body: TickerResponse = self
            .inner
            .get_json(&format!("/v3/reference/tickers/{symbol}"))
            .await?;
        Ok(body.results)
    }

    pub async fn all_tickers(
        &self,
    ) -> Result<Vec<crate::models::stocks::TickerSummary>, MassiveError> {
        let pager = Pager::<TickersResponse>::new(
            self.inner,
            "/v3/reference/tickers?market=crypto&limit=1000",
        );
        pager.collect().await
    }

    /// Aggregate bars for a crypto pair over a date range.
    ///
    /// **Note (F33):** returns a single page capped at 5000 bars; ranges
    /// longer than that silently omit the overflow. Use
    /// [`CryptoClient::aggregates_all`] to follow `next_url` across all pages.
    pub async fn aggregates(
        &self,
        symbol: &str,
        multiplier: u32,
        timespan: &str,
        from: &str,
        to: &str,
    ) -> Result<AggregateResponse, MassiveError> {
        let path = format!("/v2/aggs/ticker/{symbol}/range/{multiplier}/{timespan}/{from}/{to}");

        let query = Query::new()
            .add("adjusted", "true")
            .add("sort", "asc")
            .add("limit", "5000");

        let request = self.inner.get(&path).query(&query.pairs());
        self.inner.execute(request).await
    }

    /// Aggregate bars for a crypto pair, paginating across **all** pages.
    pub async fn aggregates_all(
        &self,
        symbol: &str,
        multiplier: u32,
        timespan: &str,
        from: &str,
        to: &str,
    ) -> Result<Vec<crate::models::common::AggregateBar>, MassiveError> {
        let path = format!("/v2/aggs/ticker/{symbol}/range/{multiplier}/{timespan}/{from}/{to}");
        let query = Query::new()
            .add("adjusted", "true")
            .add("sort", "asc")
            .add("limit", "5000");
        let first_url = format!("{path}?{}", Query::encode_pairs(query.pairs()));
        Pager::<AggregateResponse>::new(self.inner, first_url)
            .collect()
            .await
    }

    pub async fn previous_day(&self, symbol: &str) -> Result<AggregateResponse, MassiveError> {
        let path = format!("/v2/aggs/ticker/{symbol}/prev");
        let query = Query::new().add("adjusted", "true");
        let request = self.inner.get(&path).query(&query.pairs());
        self.inner.execute(request).await
    }

    pub async fn daily_market_summary(
        &self,
        date: &str,
    ) -> Result<DailyMarketSummaryResponse, MassiveError> {
        let q = Query::new().add("adjusted", "true");
        let response = self
            .inner
            .get(&format!(
                "/v2/aggs/grouped/locale/global/market/crypto/{date}"
            ))
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn daily_ticker_summary(
        &self,
        symbol: &str,
        date: &str,
    ) -> Result<DailyTickerSummaryResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/open-close/crypto/{symbol}/{date}"))
            .await
    }

    pub async fn exchanges(&self) -> Result<ExchangesResponse, MassiveError> {
        self.inner
            .get_json("/v3/reference/exchanges?asset_class=crypto")
            .await
    }

    pub async fn market_holidays(&self) -> Result<MarketHolidaysResponse, MassiveError> {
        self.inner
            .get_json("/v3/reference/market-holidays?asset_class=crypto")
            .await
    }

    pub async fn market_status(&self) -> Result<MarketStatusResponse, MassiveError> {
        self.inner
            .get_json("/v1/marketstatus/now?asset_class=crypto")
            .await
    }

    pub async fn condition_codes(&self) -> Result<ConditionCodesResponse, MassiveError> {
        self.inner
            .get_json("/v3/reference/conditions?asset_class=crypto")
            .await
    }

    pub async fn full_market_snapshot(&self) -> Result<FullMarketSnapshotResponse, MassiveError> {
        self.inner
            .get_json("/v2/snapshot/locale/global/markets/crypto/tickers")
            .await
    }

    pub async fn ticker_snapshot(
        &self,
        ticker: &str,
    ) -> Result<TickerSnapshotResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v2/snapshot/locale/global/markets/crypto/tickers/{ticker}"
            ))
            .await
    }

    pub async fn top_market_movers(
        &self,
        direction: &str,
    ) -> Result<TopMarketMoversResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v2/snapshot/locale/global/markets/crypto/{direction}"
            ))
            .await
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
            .get_json(&format!("/v1/last/trade/crypto/{ticker}"))
            .await
    }

    pub async fn last_quote(&self, ticker: &str) -> Result<LastQuoteResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/last/quote/crypto/{ticker}"))
            .await
    }

    pub async fn trades(
        &self,
        ticker: &str,
        timestamp_gte: Option<&str>,
        timestamp_lte: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::stocks::Trade>, MassiveError> {
        let q = Query::new()
            .add_opt("timestamp.gte", timestamp_gte)
            .add_opt("timestamp.lte", timestamp_lte)
            .add_opt_or("limit", limit, 5000);
        let first_url = format!(
            "/v3/trades/crypto/{ticker}?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<TradesResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn quotes(
        &self,
        ticker: &str,
        timestamp_gte: Option<&str>,
        timestamp_lte: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::stocks::Quote>, MassiveError> {
        let q = Query::new()
            .add_opt("timestamp.gte", timestamp_gte)
            .add_opt("timestamp.lte", timestamp_lte)
            .add_opt_or("limit", limit, 5000);
        let first_url = format!(
            "/v3/quotes/crypto/{ticker}?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<QuotesResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
