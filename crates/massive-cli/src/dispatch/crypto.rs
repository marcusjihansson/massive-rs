use crate::cli::CryptoCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: CryptoCommands) -> Result<(), MassiveError> {
    let crypto = client.crypto();

    match cmd {
        CryptoCommands::Ticker { symbol } => print_result!(crypto.ticker(&symbol).await),
        CryptoCommands::Aggregates {
            symbol,
            multiplier,
            timespan,
            from,
            to,
        } => {
            print_result!(
                crypto
                    .aggregates(&symbol, multiplier, &timespan, &from, &to)
                    .await
            )
        }
        CryptoCommands::AllTickers => print_result!(crypto.all_tickers().await),
        CryptoCommands::Prev { symbol } => print_result!(crypto.previous_day(&symbol).await),
        CryptoCommands::DailyMarketSummary { date } => {
            print_result!(crypto.daily_market_summary(&date).await)
        }
        CryptoCommands::DailyTickerSummary { symbol, date } => {
            print_result!(crypto.daily_ticker_summary(&symbol, &date).await)
        }
        CryptoCommands::Exchanges => print_result!(crypto.exchanges().await),
        CryptoCommands::MarketHolidays => print_result!(crypto.market_holidays().await),
        CryptoCommands::MarketStatus => print_result!(crypto.market_status().await),
        CryptoCommands::ConditionCodes => print_result!(crypto.condition_codes().await),
        CryptoCommands::FullMarket => print_result!(crypto.full_market_snapshot().await),
        CryptoCommands::Snapshot { ticker } => {
            print_result!(crypto.ticker_snapshot(&ticker).await)
        }
        CryptoCommands::TopMovers { direction } => {
            print_result!(crypto.top_market_movers(&direction).await)
        }
        CryptoCommands::Unified { tickers } => {
            let list: Vec<&str> = tickers.split(',').map(str::trim).collect();
            print_result!(crypto.unified_snapshot(&list).await)
        }
        CryptoCommands::Sma {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                crypto
                    .sma(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        CryptoCommands::Ema {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                crypto
                    .ema(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        CryptoCommands::Rsi {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                crypto
                    .rsi(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        CryptoCommands::Macd {
            ticker,
            timespan,
            series_type,
            from,
            to,
        } => {
            print_result!(
                crypto
                    .macd(&ticker, &timespan, &series_type, &from, &to)
                    .await
            )
        }
        CryptoCommands::LastTrade { ticker } => {
            print_result!(crypto.last_trade(&ticker).await)
        }
        CryptoCommands::LastQuote { ticker } => {
            print_result!(crypto.last_quote(&ticker).await)
        }
        CryptoCommands::Trades {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                crypto
                    .trades(
                        &ticker,
                        timestamp_gte.as_deref(),
                        timestamp_lte.as_deref(),
                        limit,
                    )
                    .await
            )
        }
        CryptoCommands::Quotes {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                crypto
                    .quotes(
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
