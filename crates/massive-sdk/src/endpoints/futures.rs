//! Endpoint methods for the futures asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::futures::{
    FuturesAggregateResponse, FuturesContractSnapshot, FuturesContractSnapshotResponse,
    FuturesContractsResponse, FuturesExchangesResponse, FuturesMarketStatusResponse,
    FuturesProductsResponse, FuturesQuotesResponse, FuturesSchedulesResponse,
    FuturesSnapshotsResponse, FuturesTradesResponse,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct FuturesClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> FuturesClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    /// Aggregate bars for a futures contract at a given resolution.
    ///
    /// **Note (F33):** returns a single page; if the response carries a
    /// `next_url`, this method does not follow it. Use
    /// [`FuturesClient::aggregates_all`] to paginate across all pages.
    pub async fn aggregates(
        &self,
        ticker: &str,
        resolution: &str,
        window_start: Option<&str>,
        limit: Option<u32>,
    ) -> Result<FuturesAggregateResponse, MassiveError> {
        let query = Query::new()
            .add("resolution", resolution)
            .add_opt("window_start", window_start)
            .add_opt("limit", limit);
        let request = self
            .inner
            .get(&format!("/futures/v1/aggs/{ticker}"))
            .query(&query.pairs());
        self.inner.execute(request).await
    }

    /// Aggregate bars for a futures contract, paginating across **all** pages.
    pub async fn aggregates_all(
        &self,
        ticker: &str,
        resolution: &str,
        window_start: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::futures::FuturesAggregateBar>, MassiveError> {
        let query = Query::new()
            .add("resolution", resolution)
            .add_opt("window_start", window_start)
            .add_opt("limit", limit);
        let first_url = format!(
            "/futures/v1/aggs/{ticker}?{}",
            Query::encode_pairs(query.pairs())
        );
        Pager::<FuturesAggregateResponse>::new(self.inner, first_url)
            .collect()
            .await
    }

    pub async fn products(
        &self,
        exchange: Option<&str>,
    ) -> Result<Vec<crate::models::futures::FuturesProduct>, MassiveError> {
        let q = Query::new()
            .add_opt("exchange", exchange)
            .add("limit", "1000");
        let first_url = format!("/futures/v1/products?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<FuturesProductsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn contracts(
        &self,
        product_code: Option<&str>,
        active: Option<bool>,
    ) -> Result<Vec<crate::models::futures::FuturesContract>, MassiveError> {
        let q = Query::new()
            .add_opt("product_code", product_code)
            .add_bool_opt("active", active)
            .add("limit", "1000");
        let first_url = format!("/futures/v1/contracts?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<FuturesContractsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn exchanges(&self) -> Result<FuturesExchangesResponse, MassiveError> {
        self.inner.get_json("/futures/v1/exchanges").await
    }

    pub async fn market_status(
        &self,
        exchange: Option<&str>,
    ) -> Result<FuturesMarketStatusResponse, MassiveError> {
        let q = Query::new().add_opt("exchange", exchange);
        let response = self
            .inner
            .get("/futures/v1/marketstatus")
            .query(&q.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn schedules(
        &self,
        product_code: &str,
    ) -> Result<FuturesSchedulesResponse, MassiveError> {
        self.inner
            .get_json(&format!("/futures/v1/schedules/{product_code}"))
            .await
    }

    pub async fn contract_snapshot(
        &self,
        ticker: &str,
    ) -> Result<FuturesContractSnapshotResponse, MassiveError> {
        self.inner
            .get_json(&format!("/futures/v1/snapshot/{ticker}"))
            .await
    }

    /// Real-time snapshots for a set of futures contracts from
    /// `GET /futures/v1/snapshot`. Filter by `product_code` or `ticker`,
    /// with optional `limit` and `sort`. Returns one [`FuturesContractSnapshot`]
    /// per matching contract.
    pub async fn snapshots(
        &self,
        product_code: Option<&str>,
        ticker: Option<&str>,
        limit: Option<u32>,
        sort: Option<&str>,
    ) -> Result<Vec<FuturesContractSnapshot>, MassiveError> {
        let q = Query::new()
            .add_opt("product_code", product_code)
            .add_opt("ticker", ticker)
            .add_opt("limit", limit)
            .add_opt("sort", sort);
        let first_url = format!("/futures/v1/snapshot?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<FuturesSnapshotsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn quotes(
        &self,
        ticker: &str,
        timestamp_gte: Option<&str>,
        timestamp_lte: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::futures::FuturesQuote>, MassiveError> {
        let q = Query::new()
            .add_opt("timestamp.gte", timestamp_gte)
            .add_opt("timestamp.lte", timestamp_lte)
            .add_opt_or("limit", limit, 5000);
        let first_url = format!(
            "/futures/v1/quotes/{ticker}?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<FuturesQuotesResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn trades(
        &self,
        ticker: &str,
        timestamp_gte: Option<&str>,
        timestamp_lte: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::futures::FuturesTrade>, MassiveError> {
        let q = Query::new()
            .add_opt("timestamp.gte", timestamp_gte)
            .add_opt("timestamp.lte", timestamp_lte)
            .add_opt_or("limit", limit, 5000);
        let first_url = format!(
            "/futures/v1/trades/{ticker}?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<FuturesTradesResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
