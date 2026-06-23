//! Endpoint methods for the economic_indicators asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::economy::{
    InflationExpectationsResponse, InflationResponse, LaborMarketResponse, TreasuryYieldsResponse,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct EconomicIndicatorsClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> EconomicIndicatorsClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn inflation(
        &self,
        limit: Option<u32>,
        sort: Option<&str>,
    ) -> Result<InflationResponse, MassiveError> {
        let query = Query::new().add_opt("limit", limit).add_opt("sort", sort);
        let response = self
            .inner
            .get("/fed/v1/inflation")
            .query(&query.pairs())
            .send()
            .await?;
        MassiveClient::parse_response(response).await
    }

    pub async fn inflation_expectations(
        &self,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::economy::InflationExpectation>, MassiveError> {
        let q = Query::new().add_opt_or("limit", limit, 1000);
        let first_url = format!(
            "/fed/v1/inflation-expectations?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<InflationExpectationsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn labor_market(
        &self,
        limit: Option<u32>,
    ) -> Result<Vec<crate::models::economy::LaborMarketEntry>, MassiveError> {
        let q = Query::new().add_opt_or("limit", limit, 1000);
        let first_url = format!("/fed/v1/labor-market?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<LaborMarketResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn treasury_yields(
        &self,
        date: Option<&str>,
    ) -> Result<Vec<crate::models::economy::TreasuryYield>, MassiveError> {
        let q = Query::new().add_opt("date", date).add("limit", "1000");
        let first_url = format!("/fed/v1/treasury-yields?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<TreasuryYieldsResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
