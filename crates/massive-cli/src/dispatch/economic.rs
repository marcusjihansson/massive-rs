use crate::cli::EconCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: EconCommands) -> Result<(), MassiveError> {
    let econ = client.economic_indicators();

    match cmd {
        EconCommands::Inflation { limit, sort } => {
            print_result!(econ.inflation(limit, sort.as_deref()).await)
        }
        EconCommands::InflationExpectations { limit } => {
            print_result!(econ.inflation_expectations(limit).await)
        }
        EconCommands::LaborMarket { limit } => {
            print_result!(econ.labor_market(limit).await)
        }
        EconCommands::TreasuryYields { date } => {
            print_result!(econ.treasury_yields(date.as_deref()).await)
        }
    }
}
