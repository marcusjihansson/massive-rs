use crate::cli::StocksCommands;
use crate::print_result;
use massive_sdk::client::MassiveClient;
use massive_sdk::error::MassiveError;

pub async fn handle(client: &MassiveClient, cmd: StocksCommands) -> Result<(), MassiveError> {
    let stocks = client.stocks();

    match cmd {
        StocksCommands::Ticker { symbol } => print_result!(stocks.ticker(&symbol).await),
        StocksCommands::Aggregates {
            symbol,
            multiplier,
            timespan,
            from,
            to,
        } => {
            print_result!(
                stocks
                    .aggregates(&symbol, multiplier, &timespan, &from, &to)
                    .await
            )
        }
        StocksCommands::Prev { symbol } => print_result!(stocks.previous_day(&symbol).await),
        StocksCommands::AllTickers => print_result!(stocks.all_tickers().await),
        StocksCommands::Exchanges => print_result!(stocks.exchanges().await),
        StocksCommands::MarketHolidays => print_result!(stocks.market_holidays().await),
        StocksCommands::MarketStatus => print_result!(stocks.market_status().await),
        StocksCommands::ConditionCodes { asset_class } => {
            print_result!(stocks.condition_codes(&asset_class).await)
        }
        StocksCommands::DailyMarketSummary { date } => {
            print_result!(stocks.daily_market_summary(&date).await)
        }
        StocksCommands::DailyTickerSummary { symbol, date } => {
            print_result!(stocks.daily_ticker_summary(&symbol, &date).await)
        }
        StocksCommands::Dividends {
            ticker,
            ex_dividend_date_gte,
            ex_dividend_date_lte,
            frequency,
            distribution_type,
            limit,
            sort,
        } => {
            print_result!(
                stocks
                    .dividends(
                        ticker.as_deref(),
                        ex_dividend_date_gte.as_deref(),
                        ex_dividend_date_lte.as_deref(),
                        frequency,
                        distribution_type.as_deref(),
                        limit,
                        sort.as_deref(),
                    )
                    .await
            )
        }
        StocksCommands::ReferenceDividends { ticker, limit } => {
            print_result!(stocks.reference_dividends(ticker.as_deref(), limit).await)
        }
        StocksCommands::Splits {
            ticker,
            execution_date_gte,
            execution_date_lte,
            adjustment_type,
            limit,
            sort,
        } => {
            print_result!(
                stocks
                    .splits(
                        ticker.as_deref(),
                        execution_date_gte.as_deref(),
                        execution_date_lte.as_deref(),
                        adjustment_type.as_deref(),
                        limit,
                        sort.as_deref(),
                    )
                    .await
            )
        }
        StocksCommands::ReferenceSplits { ticker, limit } => {
            print_result!(stocks.reference_splits(ticker.as_deref(), limit).await)
        }
        StocksCommands::Ipos {
            ticker,
            listing_date_gte,
            listing_date_lte,
        } => {
            print_result!(
                stocks
                    .ipos(
                        ticker.as_deref(),
                        listing_date_gte.as_deref(),
                        listing_date_lte.as_deref(),
                    )
                    .await
            )
        }
        StocksCommands::TickerEvents { ticker } => {
            print_result!(stocks.ticker_events(&ticker).await)
        }
        StocksCommands::TickerTypes => print_result!(stocks.ticker_types().await),
        StocksCommands::RelatedTickers { ticker } => {
            print_result!(stocks.related_tickers(&ticker).await)
        }
        StocksCommands::BalanceSheets { ticker } => {
            print_result!(stocks.balance_sheets(&ticker).await)
        }
        StocksCommands::CashFlow { ticker } => {
            print_result!(stocks.cash_flow_statements(&ticker).await)
        }
        StocksCommands::Income { ticker } => {
            print_result!(stocks.income_statements(&ticker).await)
        }
        StocksCommands::Ratios { ticker } => print_result!(stocks.ratios(&ticker).await),
        StocksCommands::Float { ticker } => print_result!(stocks.float(&ticker).await),
        StocksCommands::ShortInterest { ticker } => {
            print_result!(stocks.short_interest(&ticker).await)
        }
        StocksCommands::ShortVolume { ticker } => {
            print_result!(stocks.short_volume(&ticker).await)
        }
        StocksCommands::SecEdgar {
            cik,
            form_type,
            filing_date_gte,
            filing_date_lte,
        } => {
            print_result!(
                stocks
                    .sec_edgar_index(
                        cik.as_deref(),
                        form_type.as_deref(),
                        filing_date_gte.as_deref(),
                        filing_date_lte.as_deref(),
                    )
                    .await
            )
        }
        StocksCommands::TenK { ticker } => print_result!(stocks.ten_k_sections(&ticker).await),
        StocksCommands::EightK { url } => print_result!(stocks.eight_k_text(&url).await),
        StocksCommands::Form3 { ticker } => print_result!(stocks.form_3(&ticker).await),
        StocksCommands::Form4 { ticker } => print_result!(stocks.form_4(&ticker).await),
        StocksCommands::ThirteenF { cik } => {
            print_result!(stocks.thirteen_f_filings(cik.as_deref()).await)
        }
        StocksCommands::RiskFactors { ticker } => {
            print_result!(stocks.risk_factors(&ticker).await)
        }
        StocksCommands::RiskCategories => print_result!(stocks.risk_categories().await),
        StocksCommands::News {
            ticker,
            published_utc_gte,
            published_utc_lte,
        } => {
            print_result!(
                stocks
                    .news(
                        ticker.as_deref(),
                        published_utc_gte.as_deref(),
                        published_utc_lte.as_deref(),
                    )
                    .await
            )
        }
        StocksCommands::FullMarket { include_otc } => {
            print_result!(stocks.full_market_snapshot(include_otc).await)
        }
        StocksCommands::Snapshot { ticker } => {
            print_result!(stocks.ticker_snapshot(&ticker).await)
        }
        StocksCommands::TopMovers { direction } => {
            print_result!(stocks.top_market_movers(&direction).await)
        }
        StocksCommands::Unified { tickers } => {
            let list: Vec<&str> = tickers.split(',').map(str::trim).collect();
            print_result!(stocks.unified_snapshot(&list).await)
        }
        StocksCommands::Sma {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                stocks
                    .sma(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        StocksCommands::Ema {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                stocks
                    .ema(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        StocksCommands::Rsi {
            ticker,
            timespan,
            window,
            series_type,
            from,
            to,
        } => {
            print_result!(
                stocks
                    .rsi(&ticker, &timespan, window, &series_type, &from, &to)
                    .await
            )
        }
        StocksCommands::Macd {
            ticker,
            timespan,
            series_type,
            from,
            to,
        } => {
            print_result!(
                stocks
                    .macd(&ticker, &timespan, &series_type, &from, &to)
                    .await
            )
        }
        StocksCommands::LastTrade { ticker } => {
            print_result!(stocks.last_trade(&ticker).await)
        }
        StocksCommands::LastQuote { ticker } => {
            print_result!(stocks.last_quote(&ticker).await)
        }
        StocksCommands::Trades {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                stocks
                    .trades(
                        &ticker,
                        timestamp_gte.as_deref(),
                        timestamp_lte.as_deref(),
                        limit,
                    )
                    .await
            )
        }
        StocksCommands::Quotes {
            ticker,
            timestamp_gte,
            timestamp_lte,
            limit,
        } => {
            print_result!(
                stocks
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
