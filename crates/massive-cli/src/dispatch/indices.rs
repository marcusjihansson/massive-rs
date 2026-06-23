use crate::cli::IndicesCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: IndicesCommands) -> Result<(), MassiveError> {
    let indices = client.indices();

    match cmd {
        IndicesCommands::Ticker { symbol } => print_result!(indices.ticker(&symbol).await),
        IndicesCommands::Aggregates {
            symbol,
            multiplier,
            timespan,
            from,
            to,
        } => {
            print_result!(
                indices
                    .aggregates(&symbol, multiplier, &timespan, &from, &to)
                    .await
            )
        }
        IndicesCommands::AllTickers => print_result!(indices.all_tickers().await),
        IndicesCommands::Prev { symbol } => print_result!(indices.previous_day(&symbol).await),
        IndicesCommands::DailyTickerSummary { symbol, date } => {
            print_result!(indices.daily_ticker_summary(&symbol, &date).await)
        }
        IndicesCommands::MarketHolidays => print_result!(indices.market_holidays().await),
        IndicesCommands::MarketStatus => print_result!(indices.market_status().await),
        IndicesCommands::Snapshot { tickers } => {
            let list: Vec<&str> = tickers.split(',').map(str::trim).collect();
            print_result!(indices.snapshot(&list).await)
        }
        IndicesCommands::Unified { tickers } => {
            let list: Vec<&str> = tickers.split(',').map(str::trim).collect();
            print_result!(indices.unified_snapshot(&list).await)
        }
        IndicesCommands::Sma {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                indices
                    .sma(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        IndicesCommands::Ema {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                indices
                    .ema(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        IndicesCommands::Rsi {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                indices
                    .rsi(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        IndicesCommands::Macd {
            ticker,
            timespan,
            series_type,
            from,
            to,
        } => {
            print_result!(
                indices
                    .macd(&ticker, &timespan, &series_type, &from, &to)
                    .await
            )
        }
    }
}
