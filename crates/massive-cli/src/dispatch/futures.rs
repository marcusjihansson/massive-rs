use crate::cli::FuturesCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: FuturesCommands) -> Result<(), MassiveError> {
    let futures = client.futures();

    match cmd {
        FuturesCommands::Aggregates {
            ticker,
            resolution,
            window_start,
            limit,
        } => {
            print_result!(
                futures
                    .aggregates(&ticker, &resolution, window_start.as_deref(), limit)
                    .await
            )
        }
        FuturesCommands::Products { exchange } => {
            print_result!(futures.products(exchange.as_deref()).await)
        }
        FuturesCommands::Contracts {
            product_code,
            active,
        } => {
            print_result!(futures.contracts(product_code.as_deref(), active).await)
        }
        FuturesCommands::Exchanges => print_result!(futures.exchanges().await),
        FuturesCommands::MarketStatus { exchange } => {
            print_result!(futures.market_status(exchange.as_deref()).await)
        }
        FuturesCommands::Schedules { product_code } => {
            print_result!(futures.schedules(&product_code).await)
        }
        FuturesCommands::ContractSnapshot { ticker } => {
            print_result!(futures.contract_snapshot(&ticker).await)
        }
        FuturesCommands::Snapshots {
            product_code,
            ticker,
            limit,
            sort,
        } => {
            print_result!(
                futures
                    .snapshots(
                        product_code.as_deref(),
                        ticker.as_deref(),
                        limit,
                        sort.as_deref(),
                    )
                    .await
            )
        }
        FuturesCommands::Quotes {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                futures
                    .quotes(
                        &ticker,
                        timestamp_gte.as_deref(),
                        timestamp_lte.as_deref(),
                        limit,
                    )
                    .await
            )
        }
        FuturesCommands::Trades {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                futures
                    .trades(
                        &ticker,
                        timestamp_gte.as_deref(),
                        timestamp_lte.as_deref(),
                        limit,
                    )
                    .await
            )
        }
    }
}
