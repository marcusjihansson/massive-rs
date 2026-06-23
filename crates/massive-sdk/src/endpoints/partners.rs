//! Endpoint methods for the partners asset class.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use crate::models::partners::{
    Analyst, AnalystDetailsResponse, AnalystFirm, AnalystFirmResponse, AnalystInsight,
    AnalystInsightsResponse, AnalystRating, AnalystRatingsResponse, BenzingaNewsArticle,
    BenzingaNewsResponse, BullBearCase, BullsBearsSayResponse, ConsensusRating,
    ConsensusRatingsResponse, CorporateEvent, CorporateEventsResponse, CorporateGuidance,
    CorporateGuidanceResponse, EarningsEntry, EarningsResponse, EtfAnalytics, EtfAnalyticsResponse,
    EtfConstituent, EtfConstituentsResponse, EtfFundFlow, EtfFundFlowsResponse, EtfProfile,
    EtfProfilesResponse, EtfTaxonomiesResponse, EtfTaxonomy,
};
use crate::pager::Pager;
use crate::query::Query;

pub struct PartnersClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> PartnersClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub fn benzinga(&self) -> BenzingaClient<'_> {
        BenzingaClient::new(self.inner)
    }

    pub fn etf_global(&self) -> EtfGlobalClient<'_> {
        EtfGlobalClient::new(self.inner)
    }

    pub fn tmx(&self) -> TmxClient<'_> {
        TmxClient::new(self.inner)
    }
}

pub struct BenzingaClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> BenzingaClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn analyst_details(
        &self,
        analyst_id: Option<&str>,
        firm_id: Option<&str>,
    ) -> Result<Vec<Analyst>, MassiveError> {
        let q = Query::new()
            .add_opt("analyst_id", analyst_id)
            .add_opt("firm_id", firm_id)
            .add("limit", "1000");
        let first_url = format!("/v1/benzinga/analysts?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<AnalystDetailsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn firm_details(
        &self,
        firm_id: Option<&str>,
    ) -> Result<Vec<AnalystFirm>, MassiveError> {
        let q = Query::new()
            .add_opt("firm_id", firm_id)
            .add("limit", "1000");
        let first_url = format!("/v1/benzinga/firms?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<AnalystFirmResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn analyst_insights(
        &self,
        ticker: Option<&str>,
    ) -> Result<Vec<AnalystInsight>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!(
            "/v1/benzinga/analyst-insights?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<AnalystInsightsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn analyst_ratings(
        &self,
        ticker: Option<&str>,
    ) -> Result<Vec<AnalystRating>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!("/v1/benzinga/ratings?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<AnalystRatingsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn bulls_bears_say(
        &self,
        ticker: Option<&str>,
    ) -> Result<Vec<BullBearCase>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!(
            "/v1/benzinga/bulls-bears-say?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<BullsBearsSayResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn consensus_ratings(
        &self,
        ticker: Option<&str>,
    ) -> Result<Vec<ConsensusRating>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!(
            "/v1/benzinga/consensus-ratings?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<ConsensusRatingsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn corporate_guidance(
        &self,
        ticker: Option<&str>,
    ) -> Result<Vec<CorporateGuidance>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!("/v1/benzinga/guidance?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<CorporateGuidanceResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn earnings(
        &self,
        ticker: Option<&str>,
        date_gte: Option<&str>,
        date_lte: Option<&str>,
    ) -> Result<Vec<EarningsEntry>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("date.gte", date_gte)
            .add_opt("date.lte", date_lte)
            .add("limit", "1000");
        let first_url = format!("/v1/benzinga/earnings?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<EarningsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn news(
        &self,
        ticker: Option<&str>,
        published_gte: Option<&str>,
        published_lte: Option<&str>,
    ) -> Result<Vec<BenzingaNewsArticle>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("published.gte", published_gte)
            .add_opt("published.lte", published_lte)
            .add("limit", "1000")
            .add("order", "desc");
        let first_url = format!("/v1/benzinga/news?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<BenzingaNewsResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}

pub struct EtfGlobalClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> EtfGlobalClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn analytics(&self, ticker: Option<&str>) -> Result<Vec<EtfAnalytics>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!(
            "/v1/etf-global/analytics?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<EtfAnalyticsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn constituents(
        &self,
        etf_ticker: &str,
    ) -> Result<Vec<EtfConstituent>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v1/etf-global/{}/constituents?{}",
            urlencoding::encode(etf_ticker),
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<EtfConstituentsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn fund_flows(&self, ticker: Option<&str>) -> Result<Vec<EtfFundFlow>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!(
            "/v1/etf-global/fund-flows?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<EtfFundFlowsResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn profiles(&self, ticker: Option<&str>) -> Result<Vec<EtfProfile>, MassiveError> {
        let q = Query::new().add_opt("ticker", ticker).add("limit", "1000");
        let first_url = format!("/v1/etf-global/profiles?{}", Query::encode_pairs(q.pairs()));
        let pager = Pager::<EtfProfilesResponse>::new(self.inner, first_url);
        pager.collect().await
    }

    pub async fn taxonomies(&self) -> Result<Vec<EtfTaxonomy>, MassiveError> {
        let q = Query::new().add("limit", "1000");
        let first_url = format!(
            "/v1/etf-global/taxonomies?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<EtfTaxonomiesResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}

pub struct TmxClient<'a> {
    inner: &'a MassiveClient,
}

impl<'a> TmxClient<'a> {
    pub(crate) fn new(client: &'a MassiveClient) -> Self {
        Self { inner: client }
    }

    pub async fn corporate_events(
        &self,
        ticker: Option<&str>,
        event_type: Option<&str>,
        date_gte: Option<&str>,
        date_lte: Option<&str>,
    ) -> Result<Vec<CorporateEvent>, MassiveError> {
        let q = Query::new()
            .add_opt("ticker", ticker)
            .add_opt("event_type", event_type)
            .add_opt("date.gte", date_gte)
            .add_opt("date.lte", date_lte)
            .add("limit", "1000");
        let first_url = format!(
            "/v1/tmx/corporate-events?{}",
            Query::encode_pairs(q.pairs())
        );
        let pager = Pager::<CorporateEventsResponse>::new(self.inner, first_url);
        pager.collect().await
    }
}
