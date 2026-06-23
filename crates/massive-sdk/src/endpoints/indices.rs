//! Endpoint methods for the indices asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::indices::IndicesAggregateResponse;
use crate::models::stocks::{
    DailyTickerSummaryResponse, EmaResponse, MacdResponse, MarketHolidaysResponse,
    MarketStatusResponse, RsiResponse, SmaResponse, TickerDetails, TickerResponse,
    TickerSnapshotResponse, TickersResponse, UnifiedSnapshotResponse,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct IndicesClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> IndicesClient<'a> {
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
            "/v3/reference/tickers?market=indices&limit=1000",
        );
        pager.collect().await
    }

    /// Aggregate bars for an index over a date range.
    ///
    /// **Note (F33):** returns a single page capped at 5000 bars. The indices
    /// aggregates response does **not** include a `next_url`, so there is no
    /// cursor to follow; ranges longer than 5000 bars are truncated by the API.
    /// Request a narrower date range or a coarser multiplier to stay within the
    /// cap.
    pub async fn aggregates(
        &self,
        symbol: &str,
        multiplier: u32,
        timespan: &str,
        from: &str,
        to: &str,
    ) -> Result<IndicesAggregateResponse, MassiveError> {
        let path = format!("/v2/aggs/ticker/{symbol}/range/{multiplier}/{timespan}/{from}/{to}");
        let query = Query::new().add("sort", "asc").add("limit", "5000");
        let request = self.inner.get(&path).query(&query.pairs());
        self.inner.execute(request).await
    }

    pub async fn previous_day(
        &self,
        symbol: &str,
    ) -> Result<IndicesAggregateResponse, MassiveError> {
        let path = format!("/v2/aggs/ticker/{symbol}/prev");
        // For consistency with stocks/options/crypto/forex `previous_day`, request
        // adjusted values. Indices previously omitted `adjusted=true`, which made
        // its bars inconsistent with the other asset classes (F35).
        let query = Query::new().add("adjusted", "true");
        let request = self.inner.get(&path).query(&query.pairs());
        self.inner.execute(request).await
    }

    pub async fn daily_ticker_summary(
        &self,
        symbol: &str,
        date: &str,
    ) -> Result<DailyTickerSummaryResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/open-close/indices/{symbol}/{date}"))
            .await
    }

    pub async fn market_holidays(&self) -> Result<MarketHolidaysResponse, MassiveError> {
        self.inner
            .get_json("/v3/reference/market-holidays?asset_class=indices")
            .await
    }

    pub async fn market_status(&self) -> Result<MarketStatusResponse, MassiveError> {
        self.inner
            .get_json("/v1/marketstatus/now?asset_class=indices")
            .await
    }

    pub async fn snapshot(&self, tickers: &[&str]) -> Result<TickerSnapshotResponse, MassiveError> {
        let q = Query::new().add("tickers.any_of", tickers.join(","));
        let response = self
            .inner
            .get("/v3/snapshot/indices")
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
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
}
