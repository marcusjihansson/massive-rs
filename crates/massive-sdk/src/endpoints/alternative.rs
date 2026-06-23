//! Endpoint methods for the alternative asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::alternative::{
    MerchantAggregate, MerchantAggregatesResponse, MerchantHierarchyResponse, MerchantNode,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct AlternativeClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> AlternativeClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn merchant_aggregates(
        &self,
        ticker: Option<&str>,
        sector: Option<&str>,
        country: Option<&str>,
        period_gte: Option<&str>,
        period_lte: Option<&str>,
    ) -> Result<Vec<MerchantAggregate>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("sector", sector)
            .add_opt("country", country)
            .add_opt("period.gte", period_gte)
            .add_opt("period.lte", period_lte)
            .add("limit", "1000");

        let first_url = format!(
            "/v3/consumer-spending/merchants/aggregates?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<MerchantAggregatesResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn merchant_hierarchy(
        &self,
        sector: Option<&str>,
    ) -> Result<Vec<MerchantNode>, MassiveError> {
        let q = Query::new().add_opt("sector", sector).add("limit", "1000");
        let first_url = format!(
            "/v3/consumer-spending/merchants/hierarchy?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<MerchantHierarchyResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
