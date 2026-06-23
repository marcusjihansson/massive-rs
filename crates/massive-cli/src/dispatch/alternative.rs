use crate::cli::AltCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: AltCommands) -> Result<(), MassiveError> {
    let alt = client.alternative();

    match cmd {
        AltCommands::MerchantAggregates {
            ticker,
            sector,
            country,
            period_gte,
            period_lte,
        } => {
            let t = ticker.as_deref();
            let s = sector.as_deref();
            let c = country.as_deref();
            let p1 = period_gte.as_deref();
            let p2 = period_lte.as_deref();
            print_result!(alt.merchant_aggregates(t, s, c, p1, p2).await)
        }
        AltCommands::MerchantHierarchy { sector } => {
            let s = sector.as_deref();
            print_result!(alt.merchant_hierarchy(s).await)
        }
    }
}
