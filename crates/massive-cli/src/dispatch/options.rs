use crate::cli::OptionsCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: OptionsCommands) -> Result<(), MassiveError> {
    let options = client.options();

    match cmd {
        OptionsCommands::Contract { options_ticker } => {
            print_result!(options.contract(&options_ticker).await)
        }
        OptionsCommands::Aggregates {
            options_ticker,
            multiplier,
            timespan,
            from,
            to,
        } => {
            print_result!(
                options
                    .aggregates(&options_ticker, multiplier, &timespan, &from, &to)
                    .await
            )
        }
        OptionsCommands::Chain {
            underlying,
            strike_price,
            strike_price_gte,
            strike_price_lte,
            expiration_date,
            expiration_date_gte,
            expiration_date_lte,
            contract_type,
            order,
            limit,
            sort,
        } => {
            print_result!(
                options
                    .chain(
                        &underlying,
                        strike_price,
                        strike_price_gte,
                        strike_price_lte,
                        expiration_date.as_deref(),
                        expiration_date_gte.as_deref(),
                        expiration_date_lte.as_deref(),
                        contract_type.as_deref(),
                        order.as_deref(),
                        limit,
                        sort.as_deref(),
                    )
                    .await
            )
        }
        OptionsCommands::AllContracts {
            underlying,
            expiration_date,
            contract_type,
        } => {
            print_result!(
                options
                    .all_contracts(
                        underlying.as_deref(),
                        expiration_date.as_deref(),
                        contract_type.as_deref(),
                    )
                    .await
            )
        }
        OptionsCommands::Prev { options_ticker } => {
            print_result!(options.previous_day(&options_ticker).await)
        }
        OptionsCommands::DailyTickerSummary {
            options_ticker,
            date,
        } => {
            print_result!(options.daily_ticker_summary(&options_ticker, &date).await)
        }
        OptionsCommands::Exchanges => print_result!(options.exchanges().await),
        OptionsCommands::MarketHolidays => print_result!(options.market_holidays().await),
        OptionsCommands::MarketStatus => print_result!(options.market_status().await),
        OptionsCommands::ConditionCodes => print_result!(options.condition_codes().await),
        OptionsCommands::ContractSnapshot {
            underlying,
            options_ticker,
        } => {
            print_result!(
                options
                    .contract_snapshot(&underlying, &options_ticker)
                    .await
            )
        }
        OptionsCommands::Unified { tickers } => {
            let list: Vec<&str> = tickers.split(',').map(str::trim).collect();
            print_result!(options.unified_snapshot(&list).await)
        }
        OptionsCommands::Sma {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                options
                    .sma(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        OptionsCommands::Ema {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                options
                    .ema(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        OptionsCommands::Rsi {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                options
                    .rsi(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        OptionsCommands::Macd {
            ticker,
            timespan,
            series_type,
            from,
            to,
        } => {
            print_result!(
                options
                    .macd(&ticker, &timespan, &series_type, &from, &to)
                    .await
            )
        }
        OptionsCommands::LastTrade { ticker } => {
            print_result!(options.last_trade(&ticker).await)
        }
        OptionsCommands::Trades {
            options_ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                options
                    .trades(
                        &options_ticker,
                        timestamp_gte.as_deref(),
                        timestamp_lte.as_deref(),
                        limit,
                    )
                    .await
            )
        }
        OptionsCommands::Quotes {
            options_ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                options
                    .quotes(
                        &options_ticker,
                        timestamp_gte.as_deref(),
                        timestamp_lte.as_deref(),
                        limit,
                    )
                    .await
            )
        }
    }
}
