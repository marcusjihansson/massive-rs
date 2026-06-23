use crate::cli::ForexCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: ForexCommands) -> Result<(), MassiveError> {
    let forex = client.forex();

    match cmd {
        ForexCommands::Aggregates {
            symbol,
            multiplier,
            timespan,
            from,
            to,
        } => {
            print_result!(
                forex
                    .aggregates(&symbol, multiplier, &timespan, &from, &to)
                    .await
            )
        }
        ForexCommands::Convert {
            from,
            to,
            amount,
            precision,
        } => {
            print_result!(forex.convert(&from, &to, amount, precision).await)
        }
        ForexCommands::Prev { symbol } => print_result!(forex.previous_day(&symbol).await),
        ForexCommands::DailyMarketSummary { date } => {
            print_result!(forex.daily_market_summary(&date).await)
        }
        ForexCommands::DailyTickerSummary { symbol, date } => {
            print_result!(forex.daily_ticker_summary(&symbol, &date).await)
        }
        ForexCommands::Exchanges => print_result!(forex.exchanges().await),
        ForexCommands::MarketHolidays => print_result!(forex.market_holidays().await),
        ForexCommands::MarketStatus => print_result!(forex.market_status().await),
        ForexCommands::ConditionCodes => print_result!(forex.condition_codes().await),
        ForexCommands::Ticker { symbol } => print_result!(forex.ticker(&symbol).await),
        ForexCommands::AllTickers => print_result!(forex.all_tickers().await),
        ForexCommands::FullMarket => print_result!(forex.full_market_snapshot().await),
        ForexCommands::Snapshot { ticker } => {
            print_result!(forex.ticker_snapshot(&ticker).await)
        }
        ForexCommands::TopMovers { direction } => {
            print_result!(forex.top_market_movers(&direction).await)
        }
        ForexCommands::Unified { tickers } => {
            let list: Vec<&str> = tickers.split(',').map(str::trim).collect();
            print_result!(forex.unified_snapshot(&list).await)
        }
        ForexCommands::Sma {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                forex
                    .sma(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        ForexCommands::Ema {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                forex
                    .ema(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        ForexCommands::Rsi {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                forex
                    .rsi(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        ForexCommands::Macd {
            ticker,
            timespan,
            series_type,
            from,
            to,
        } => {
            print_result!(
                forex
                    .macd(&ticker, &timespan, &series_type, &from, &to)
                    .await
            )
        }
        ForexCommands::LastQuote { ticker } => {
            print_result!(forex.last_quote(&ticker).await)
        }
        ForexCommands::Quotes {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                forex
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
