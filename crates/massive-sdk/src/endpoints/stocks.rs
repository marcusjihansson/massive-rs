//! Endpoint methods for the stocks asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::common::AggregateResponse;
use crate::models::stocks::{
    BalanceSheetsResponse, CashFlowStatementsResponse, ConditionCodesResponse,
    DailyMarketSummaryResponse, DailyTickerSummaryResponse, DividendV2, DividendsResponse,
    DividendsV2Response, ExchangesResponse, Form3Response, Form4Response, IncomeStatementsResponse,
    IposResponse, MarketHolidaysResponse, MarketStatusResponse, NewsResponse, QuotesResponse,
    RatiosResponse, RiskCategoriesResponse, RiskFactorsResponse, SecEdgarIndexResponse,
    ShortInterestResponse, ShortVolumeResponse, SplitsResponse, SplitsV2Response, StockSplitV2,
    ThirteenFFilingsResponse, TickerDetails, TickerEventsResponse, TickerResponse, TickersResponse,
    TradesResponse,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct StocksClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> StocksClient<'a> {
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

    /// Aggregate bars for a ticker over a date range.
    ///
    /// **Note (F33):** this returns a single page capped at the API's per-request
    /// limit (here 5000 bars). If the requested range contains more than 5000
    /// bars, the response includes a `next_url` that this method does **not**
    /// follow — the remaining bars are silently omitted. To fetch every bar
    /// across all pages for a long range, use [`StocksClient::aggregates_all`].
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

    /// Aggregate bars for a ticker, paginating across **all** pages.
    ///
    /// Unlike [`StocksClient::aggregates`], this follows the API's `next_url`
    /// cursor until exhausted, so ranges containing more than the per-request
    /// cap (5000 bars) return every bar rather than a silently-truncated first
    /// page. Because it is unbounded, prefer bounding it with a hard page cap
    /// via [`crate::pager::Pager::collect_max`] if you only need a sample.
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

        let response = self.inner.get(&path).query(&query.pairs());

        self.inner.execute(response).await
    }

    pub async fn all_tickers(
        &self,
    ) -> Result<Vec<crate::models::stocks::TickerSummary>, MassiveError> {
        let pager = Pager::<TickersResponse>::new(self.inner, "/v3/reference/tickers?limit=1000");
        pager.collect().await
    }

    pub async fn exchanges(&self) -> Result<ExchangesResponse, MassiveError> {
        self.inner.get_json("/v3/reference/exchanges").await
    }

    pub async fn market_holidays(&self) -> Result<MarketHolidaysResponse, MassiveError> {
        self.inner.get_json("/v3/reference/market-holidays").await
    }

    pub async fn market_status(&self) -> Result<MarketStatusResponse, MassiveError> {
        self.inner.get_json("/v1/marketstatus/now").await
    }

    pub async fn condition_codes(
        &self,
        asset_class: &str,
    ) -> Result<ConditionCodesResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v3/reference/conditions?asset_class={asset_class}"
            ))
            .await
    }

    pub async fn daily_market_summary(
        &self,
        date: &str,
    ) -> Result<DailyMarketSummaryResponse, MassiveError> {
        let query = Query::new().add("adjusted", "true");

        let response = self
            .inner
            .get(&format!("/v2/aggs/grouped/locale/us/market/stocks/{date}"))
            .query(&query.pairs())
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
            .get_json(&format!("/v1/open-close/{symbol}/{date}"))
            .await
    }

    /// **Deprecated** — alias for the legacy `/v3/reference/dividends`
    /// endpoint. Use [`StocksClient::dividends`] for the current
    /// `/stocks/v1/dividends` endpoint with the richer response shape
    /// (`cash_amount`, `distribution_type`, `historical_adjustment_factor`).
    pub async fn reference_dividends(
        &self,
        ticker: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::stocks::Dividend>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("limit", limit);

        let first_url = format!("/v3/reference/dividends?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<DividendsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    /// Historical cash dividend distributions from `/stocks/v1/dividends`.
    ///
    /// Replaces the deprecated [`StocksClient::reference_dividends`] and
    /// returns the richer [`DividendV2`] shape (with
    /// `cash_amount`, `currency`, `distribution_type`, and
    /// `historical_adjustment_factor`).
    #[allow(clippy::too_many_arguments)]
    pub async fn dividends(
        &self,
        ticker: Option<&str>,
        ex_dividend_date_gte: Option<&str>,
        ex_dividend_date_lte: Option<&str>,
        frequency: Option<i64>,
        distribution_type: Option<&str>,
        limit: Option<u32>,
        sort: Option<&str>,
    ) -> Result<Vec<DividendV2>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("ex_dividend_date.gte", ex_dividend_date_gte)
            .add_opt("ex_dividend_date.lte", ex_dividend_date_lte)
            .add_opt("frequency", frequency)
            .add_opt("distribution_type", distribution_type)
            .add_opt("limit", limit)
            .add_opt("sort", sort);

        let first_url = format!("/stocks/v1/dividends?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<DividendsV2Response>::new(self.inner, first_url);
        pager.collect().await
    }

    /// **Deprecated** — alias for the legacy `/v3/reference/splits`
    /// endpoint. Use [`StocksClient::splits`] for the current
    /// `/stocks/v1/splits` endpoint with the richer response shape
    /// (`adjustment_type`, `historical_adjustment_factor`).
    pub async fn reference_splits(
        &self,
        ticker: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::stocks::StockSplit>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("limit", limit);

        let first_url = format!("/v3/reference/splits?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<SplitsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    /// Historical stock split events from `/stocks/v1/splits`.
    ///
    /// Replaces the deprecated [`StocksClient::reference_splits`] and
    /// returns the richer [`StockSplitV2`] shape (with `adjustment_type`
    /// and `historical_adjustment_factor`).
    pub async fn splits(
        &self,
        ticker: Option<&str>,
        execution_date_gte: Option<&str>,
        execution_date_lte: Option<&str>,
        adjustment_type: Option<&str>,
        limit: Option<u32>,
        sort: Option<&str>,
    ) -> Result<Vec<StockSplitV2>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("execution_date.gte", execution_date_gte)
            .add_opt("execution_date.lte", execution_date_lte)
            .add_opt("adjustment_type", adjustment_type)
            .add_opt("limit", limit)
            .add_opt("sort", sort);

        let first_url = format!("/stocks/v1/splits?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<SplitsV2Response>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn ticker_events(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::TickerChange>, MassiveError> {
        let q = Query::new().add("ticker", ticker).add("limit", "1000");
        let first_url = format!(
            "/v3/reference/tickers/{ticker}/events?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<TickerEventsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn ipos(
        &self,
        ticker: Option<&str>,
        listing_date_gte: Option<&str>,
        listing_date_lte: Option<&str>,
    ) -> Result<Vec<crate::models::stocks::Ipo>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("listing_date.gte", listing_date_gte)
            .add_opt("listing_date.lte", listing_date_lte)
            .add("limit", "1000");

        let first_url = format!("/v3/reference/ipos?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<IposResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn ticker_types(
        &self,
    ) -> Result<crate::models::stocks::TickerTypesResponse, MassiveError> {
        self.inner.get_json("/v3/reference/tickers/types").await
    }

    pub async fn related_tickers(
        &self,
        ticker: &str,
    ) -> Result<crate::models::stocks::RelatedTickersResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/related-companies/{ticker}"))
            .await
    }

    pub async fn balance_sheets(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::BalanceSheet>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/financials/balance-sheets?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<BalanceSheetsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn cash_flow_statements(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::CashFlowStatement>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/financials/cash-flow-statements?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<CashFlowStatementsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn income_statements(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::IncomeStatement>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/financials/income-statements?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<IncomeStatementsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn ratios(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::FinancialRatio>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/financials/ratios?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<RatiosResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn float(
        &self,
        ticker: &str,
    ) -> Result<crate::models::stocks::FloatResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v3/reference/float/{ticker}"))
            .await
    }

    pub async fn short_interest(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::ShortInterest>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/short-interest?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<ShortInterestResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn short_volume(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::ShortVolume>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/short-volume?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<ShortVolumeResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn sec_edgar_index(
        &self,
        cik: Option<&str>,
        form_type: Option<&str>,
        filing_date_gte: Option<&str>,
        filing_date_lte: Option<&str>,
    ) -> Result<Vec<crate::models::stocks::SecEdgarIndexEntry>, MassiveError> {
        let q = Query::new()
            .add_opt("cik", cik)
            .add_opt("form_type", form_type)
            .add_opt("filing_date.gte", filing_date_gte)
            .add_opt("filing_date.lte", filing_date_lte)
            .add("limit", "1000");

        let first_url = format!("/v1/edgar?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<SecEdgarIndexResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn ten_k_sections(
        &self,
        ticker: &str,
    ) -> Result<crate::models::stocks::TenKSectionsResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v1/reference/financials/10-K/{ticker}"))
            .await
    }

    pub async fn eight_k_text(
        &self,
        url: &str,
    ) -> Result<crate::models::stocks::EightKTextResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v1/reference/financials/8-K?url={}",
                urlencoding::encode(url)
            ))
            .await
    }

    pub async fn form_3(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::InsiderFiling>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/insider-filings/form-3?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<Form3Response>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn form_4(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::InsiderFiling>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/insider-filings/form-4?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<Form4Response>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn thirteen_f_filings(
        &self,
        cik: Option<&str>,
    ) -> Result<Vec<crate::models::stocks::ThirteenFFiling>, MassiveError> {
        let q = Query::new().add_opt("cik", cik).add("limit", "1000");

        let first_url = format!("/v3/reference/13F?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<ThirteenFFilingsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn risk_factors(
        &self,
        ticker: &str,
    ) -> Result<Vec<crate::models::stocks::RiskFactor>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/risk-factors?ticker={ticker}&{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<RiskFactorsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn risk_categories(
        &self,
    ) -> Result<Vec<crate::models::stocks::RiskCategory>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v3/reference/risk-factors/categories?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<RiskCategoriesResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn news(
        &self,
        ticker: Option<&str>,
        published_utc_gte: Option<&str>,
        published_utc_lte: Option<&str>,
    ) -> Result<Vec<crate::models::stocks::NewsArticle>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("published_utc.gte", published_utc_gte)
            .add_opt("published_utc.lte", published_utc_lte)
            .add("limit", "1000")
            .add("order", "desc");

        let first_url = format!("/v2/reference/news?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<NewsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn full_market_snapshot(
        &self,
        include_otc: Option<bool>,
    ) -> Result<crate::models::stocks::FullMarketSnapshotResponse, MassiveError> {
        let q = Query::new().add_bool_opt("include_otc", include_otc);
        let response = self
            .inner
            .get("/v2/snapshot/locale/us/markets/stocks/tickers")
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn ticker_snapshot(
        &self,
        ticker: &str,
    ) -> Result<crate::models::stocks::TickerSnapshotResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v2/snapshot/locale/us/markets/stocks/tickers/{ticker}"
            ))
            .await
    }

    pub async fn top_market_movers(
        &self,
        direction: &str,
    ) -> Result<crate::models::stocks::TopMarketMoversResponse, MassiveError> {
        self.inner
            .get_json(&format!(
                "/v2/snapshot/locale/us/markets/stocks/{direction}"
            ))
            .await
    }

    pub async fn unified_snapshot(
        &self,
        tickers: &[&str],
    ) -> Result<crate::models::stocks::UnifiedSnapshotResponse, MassiveError> {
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
    ) -> Result<crate::models::stocks::SmaResponse, MassiveError> {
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
    ) -> Result<crate::models::stocks::EmaResponse, MassiveError> {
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
    ) -> Result<crate::models::stocks::RsiResponse, MassiveError> {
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
    ) -> Result<crate::models::stocks::MacdResponse, MassiveError> {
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

    pub async fn last_trade(
        &self,
        ticker: &str,
    ) -> Result<crate::models::stocks::LastTradeResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v2/last/trade/{ticker}"))
            .await
    }

    pub async fn last_quote(
        &self,
        ticker: &str,
    ) -> Result<crate::models::stocks::LastQuoteResponse, MassiveError> {
        self.inner
            .get_json(&format!("/v2/last/quote/{ticker}"))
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

        let first_url = format!("/v3/trades/{ticker}?{}", Query::encode_pairs(q.pairs()));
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

        let first_url = format!("/v3/quotes/{ticker}?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<QuotesResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
