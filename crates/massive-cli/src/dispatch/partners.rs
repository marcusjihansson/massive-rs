use crate::cli::{BenzingaCliCommands, EtfCliCommands, PartnersCliCommands, TmxCliCommands};
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: PartnersCliCommands) -> Result<(), MassiveError> {
    match cmd {
        PartnersCliCommands::Benzinga(sub) => handle_benzinga(client, sub).await,
        PartnersCliCommands::Etf(sub) => handle_etf(client, sub).await,
        PartnersCliCommands::Tmx(sub) => handle_tmx(client, sub).await,
    }
}

async fn handle_benzinga(
    client: &MassiveClient,
    cmd: BenzingaCliCommands,
) -> Result<(), MassiveError> {
    let partners = client.partners();
    let bz = partners.benzinga();

    match cmd {
        BenzingaCliCommands::AnalystDetails {
            analyst_id,
            firm_id,
        } => {
            let a = analyst_id.as_deref();
            let f = firm_id.as_deref();
            print_result!(bz.analyst_details(a, f).await)
        }
        BenzingaCliCommands::FirmDetails { firm_id } => {
            let f = firm_id.as_deref();
            print_result!(bz.firm_details(f).await)
        }
        BenzingaCliCommands::AnalystInsights { ticker } => {
            let t = ticker.as_deref();
            print_result!(bz.analyst_insights(t).await)
        }
        BenzingaCliCommands::AnalystRatings { ticker } => {
            let t = ticker.as_deref();
            print_result!(bz.analyst_ratings(t).await)
        }
        BenzingaCliCommands::BullsBearsSay { ticker } => {
            let t = ticker.as_deref();
            print_result!(bz.bulls_bears_say(t).await)
        }
        BenzingaCliCommands::ConsensusRatings { ticker } => {
            let t = ticker.as_deref();
            print_result!(bz.consensus_ratings(t).await)
        }
        BenzingaCliCommands::CorporateGuidance { ticker } => {
            let t = ticker.as_deref();
            print_result!(bz.corporate_guidance(t).await)
        }
        BenzingaCliCommands::Earnings {
            ticker,
            date_gte,
            date_lte,
        } => {
            let t = ticker.as_deref();
            let d1 = date_gte.as_deref();
            let d2 = date_lte.as_deref();
            print_result!(bz.earnings(t, d1, d2).await)
        }
        BenzingaCliCommands::News {
            ticker,
            published_gte,
            published_lte,
        } => {
            let t = ticker.as_deref();
            let p1 = published_gte.as_deref();
            let p2 = published_lte.as_deref();
            print_result!(bz.news(t, p1, p2).await)
        }
    }
}

async fn handle_etf(client: &MassiveClient, cmd: EtfCliCommands) -> Result<(), MassiveError> {
    let partners = client.partners();
    let etf = partners.etf_global();

    match cmd {
        EtfCliCommands::Analytics { ticker } => {
            let t = ticker.as_deref();
            print_result!(etf.analytics(t).await)
        }
        EtfCliCommands::Constituents { etf_ticker } => {
            print_result!(etf.constituents(&etf_ticker).await)
        }
        EtfCliCommands::FundFlows { ticker } => {
            let t = ticker.as_deref();
            print_result!(etf.fund_flows(t).await)
        }
        EtfCliCommands::Profiles { ticker } => {
            let t = ticker.as_deref();
            print_result!(etf.profiles(t).await)
        }
        EtfCliCommands::Taxonomies => print_result!(etf.taxonomies().await),
    }
}

async fn handle_tmx(client: &MassiveClient, cmd: TmxCliCommands) -> Result<(), MassiveError> {
    let partners = client.partners();
    let tmx = partners.tmx();

    match cmd {
        TmxCliCommands::CorporateEvents {
            ticker,
            event_type,
            date_gte,
            date_lte,
        } => {
            let t = ticker.as_deref();
            let e = event_type.as_deref();
            let d1 = date_gte.as_deref();
            let d2 = date_lte.as_deref();
            print_result!(tmx.corporate_events(t, e, d1, d2).await)
        }
    }
}
