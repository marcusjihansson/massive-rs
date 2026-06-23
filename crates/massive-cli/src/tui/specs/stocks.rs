//! Endpoint specs for the `stocks` asset (39 specs).

use crate::tui::spec::{TuiSpec, date, flag, number, text, tickers};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        // Ticker overview
        tui_spec! {
            asset: Stocks,
            name: "ticker",
            desc: "Single ticker overview (name, market, market cap, etc.)",
            args: [text("symbol", "Ticker symbol", true)],
            run: |c, a| c.stocks().ticker(&a[0]),
        },
        // Aggregates
        tui_spec! {
            asset: Stocks,
            name: "aggregates",
            desc: "OHLC bars for a date range",
            args: [
                text("symbol", "Ticker symbol", true),
                number("multiplier", "Bar size (1, 5, 30, ...)", true),
                text("timespan", "Timespan (day, hour, minute)", true),
                date("from", "Start date (YYYY-MM-DD)", true),
                date("to", "End date (YYYY-MM-DD)", true),
            ],
            run: |c, a| c.stocks().aggregates(
                &a[0], a[1].parse().unwrap_or(1), &a[2], &a[3], &a[4]
            ),
        },
        // Previous day
        tui_spec! {
            asset: Stocks,
            name: "previous_day",
            desc: "Previous trading day's bar",
            args: [text("symbol", "Ticker symbol", true)],
            run: |c, a| c.stocks().previous_day(&a[0]),
        },
        // All tickers (paginated)
        tui_spec! {
            asset: Stocks,
            name: "all_tickers",
            desc: "List all U.S. tickers (paginated)",
            args: [],
            run: |c, _args| c.stocks().all_tickers(),
        },
        // Market ops: exchanges
        tui_spec! {
            asset: Stocks,
            name: "exchanges",
            desc: "List of stock exchanges",
            args: [],
            run: |c, _args| c.stocks().exchanges(),
        },
        // Market ops: holidays
        tui_spec! {
            asset: Stocks,
            name: "market_holidays",
            desc: "Upcoming market holidays",
            args: [],
            run: |c, _args| c.stocks().market_holidays(),
        },
        // Market ops: market status
        tui_spec! {
            asset: Stocks,
            name: "market_status",
            desc: "Current market status (open/closed)",
            args: [],
            run: |c, _args| c.stocks().market_status(),
        },
        // Condition codes
        tui_spec! {
            asset: Stocks,
            name: "condition_codes",
            desc: "Trade and quote condition codes",
            args: [text("asset_class", "Asset class (stocks/options/...)", true)],
            run: |c, a| c.stocks().condition_codes(&a[0]),
        },
        // Daily market summary
        tui_spec! {
            asset: Stocks,
            name: "daily_market_summary",
            desc: "OHLC summary for all stocks on a date",
            args: [date("date", "Trading date (YYYY-MM-DD)", true)],
            run: |c, a| c.stocks().daily_market_summary(&a[0]),
        },
        // Daily ticker summary
        tui_spec! {
            asset: Stocks,
            name: "daily_ticker_summary",
            desc: "OHLC for one ticker on a specific date",
            args: [
                text("symbol", "Ticker symbol", true),
                date("date", "Trading date (YYYY-MM-DD)", true),
            ],
            run: |c, a| c.stocks().daily_ticker_summary(&a[0], &a[1]),
        },
        // Dividends (current /stocks/v1/dividends endpoint)
        tui_spec! {
            asset: Stocks,
            name: "dividends",
            desc: "Dividend history (with adjustment factors)",
            args: [
                text("ticker", "Ticker symbol", false),
                date("ex_dividend_date_gte", "Ex-div date >= (YYYY-MM-DD)", false),
                date("ex_dividend_date_lte", "Ex-div date <= (YYYY-MM-DD)", false),
                number("frequency", "Times per year (e.g. 4 quarterly)", false),
                text("distribution_type", "Distribution type (recurring/special/...)", false),
                number("limit", "Max results", false),
                text("sort", "Sort columns (e.g. ticker.asc)", false),
            ],
            run: |c, a| c.stocks().dividends(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
                if a[4].is_empty() { None } else { Some(a[4].as_str()) },
                a[5].parse().ok(),
                if a[6].is_empty() { None } else { Some(a[6].as_str()) },
            ),
        },
        // Dividends (deprecated /v3/reference/dividends endpoint)
        tui_spec! {
            asset: Stocks,
            name: "reference_dividends",
            desc: "DEPRECATED: legacy dividend reference (filtered by ticker)",
            args: [
                text("ticker", "Ticker symbol", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.stocks().reference_dividends(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                a[1].parse().ok(),
            ),
        },
        // Splits (current /stocks/v1/splits endpoint)
        tui_spec! {
            asset: Stocks,
            name: "splits",
            desc: "Stock split history (with adjustment factors)",
            args: [
                text("ticker", "Ticker symbol", false),
                date("execution_date_gte", "Execution date >= (YYYY-MM-DD)", false),
                date("execution_date_lte", "Execution date <= (YYYY-MM-DD)", false),
                text("adjustment_type", "Adjustment type (forward_split/reverse_split/stock_dividend)", false),
                number("limit", "Max results", false),
                text("sort", "Sort columns (e.g. execution_date.desc)", false),
            ],
            run: |c, a| c.stocks().splits(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                if a[3].is_empty() { None } else { Some(a[3].as_str()) },
                a[4].parse().ok(),
                if a[5].is_empty() { None } else { Some(a[5].as_str()) },
            ),
        },
        // Splits (deprecated /v3/reference/splits endpoint)
        tui_spec! {
            asset: Stocks,
            name: "reference_splits",
            desc: "DEPRECATED: legacy stock split reference (filtered by ticker)",
            args: [
                text("ticker", "Ticker symbol", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.stocks().reference_splits(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                a[1].parse().ok(),
            ),
        },
        // IPOs
        tui_spec! {
            asset: Stocks,
            name: "ipos",
            desc: "IPO listings (filtered by ticker, date range)",
            args: [
                text("ticker", "Ticker symbol", false),
                date("listing_date_gte", "Listing date >= (YYYY-MM-DD)", false),
                date("listing_date_lte", "Listing date <= (YYYY-MM-DD)", false),
            ],
            run: |c, a| c.stocks().ipos(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
            ),
        },
        // Ticker events
        tui_spec! {
            asset: Stocks,
            name: "ticker_events",
            desc: "Timeline of key events for a ticker",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().ticker_events(&a[0]),
        },
        // Ticker types
        tui_spec! {
            asset: Stocks,
            name: "ticker_types",
            desc: "List of all ticker types",
            args: [],
            run: |c, _args| c.stocks().ticker_types(),
        },
        // Related tickers
        tui_spec! {
            asset: Stocks,
            name: "related_tickers",
            desc: "Tickers related by news/returns analysis",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().related_tickers(&a[0]),
        },
        // Balance sheets
        tui_spec! {
            asset: Stocks,
            name: "balance_sheets",
            desc: "Quarterly/annual balance sheet data",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().balance_sheets(&a[0]),
        },
        // Cash flow statements
        tui_spec! {
            asset: Stocks,
            name: "cash_flow_statements",
            desc: "Quarterly/annual cash flow data",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().cash_flow_statements(&a[0]),
        },
        // Income statements
        tui_spec! {
            asset: Stocks,
            name: "income_statements",
            desc: "Quarterly/annual income statement data",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().income_statements(&a[0]),
        },
        // Ratios
        tui_spec! {
            asset: Stocks,
            name: "ratios",
            desc: "Financial ratios (P/E, debt/equity, etc.)",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().ratios(&a[0]),
        },
        // Float
        tui_spec! {
            asset: Stocks,
            name: "float",
            desc: "Latest free float for a ticker",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().float(&a[0]),
        },
        // Short interest
        tui_spec! {
            asset: Stocks,
            name: "short_interest",
            desc: "Short interest history (bi-weekly)",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().short_interest(&a[0]),
        },
        // Short volume
        tui_spec! {
            asset: Stocks,
            name: "short_volume",
            desc: "Daily aggregated short sale volume",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().short_volume(&a[0]),
        },
        // SEC EDGAR index
        tui_spec! {
            asset: Stocks,
            name: "sec_edgar_index",
            desc: "Master index of SEC EDGAR filings",
            args: [
                text("cik", "CIK", false),
                text("form_type", "Form type (e.g. 10-K)", false),
                date("filing_date_gte", "Filing date >= (YYYY-MM-DD)", false),
                date("filing_date_lte", "Filing date <= (YYYY-MM-DD)", false),
            ],
            run: |c, a| c.stocks().sec_edgar_index(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                if a[3].is_empty() { None } else { Some(a[3].as_str()) },
            ),
        },
        // 10-K sections
        tui_spec! {
            asset: Stocks,
            name: "ten_k_sections",
            desc: "Parsed sections from a 10-K filing",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().ten_k_sections(&a[0]),
        },
        // 8-K text
        tui_spec! {
            asset: Stocks,
            name: "eight_k_text",
            desc: "Parsed text from an 8-K filing (by SEC URL)",
            args: [text("url", "SEC URL of the 8-K filing", true)],
            run: |c, a| c.stocks().eight_k_text(&a[0]),
        },
        // Form 3
        tui_spec! {
            asset: Stocks,
            name: "form_3",
            desc: "Insider Form 3 filings (initial ownership)",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().form_3(&a[0]),
        },
        // Form 4
        tui_spec! {
            asset: Stocks,
            name: "form_4",
            desc: "Insider Form 4 filings (ownership changes)",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().form_4(&a[0]),
        },
        // 13-F filings
        tui_spec! {
            asset: Stocks,
            name: "thirteen_f_filings",
            desc: "13-F institutional holdings filings",
            args: [text("cik", "CIK (optional)", false)],
            run: |c, a| c.stocks().thirteen_f_filings(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        // Risk factors
        tui_spec! {
            asset: Stocks,
            name: "risk_factors",
            desc: "Standardized risk factor disclosures",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().risk_factors(&a[0]),
        },
        // Risk categories
        tui_spec! {
            asset: Stocks,
            name: "risk_categories",
            desc: "Standardized risk factor taxonomy",
            args: [],
            run: |c, _args| c.stocks().risk_categories(),
        },
        // News
        tui_spec! {
            asset: Stocks,
            name: "news",
            desc: "Recent news articles for a ticker",
            args: [
                text("ticker", "Ticker symbol", false),
                date("published_utc_gte", "Published >= (YYYY-MM-DD)", false),
                date("published_utc_lte", "Published <= (YYYY-MM-DD)", false),
            ],
            run: |c, a| c.stocks().news(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
            ),
        },
        // Full market snapshot
        tui_spec! {
            asset: Stocks,
            name: "full_market_snapshot",
            desc: "Snapshot of the entire U.S. stock market",
            args: [flag("include_otc", "Include OTC (true/false)", false)],
            run: |c, a| c.stocks().full_market_snapshot(
                if a[0].is_empty() { None } else { a[0].parse().ok() }
            ),
        },
        // Ticker snapshot
        tui_spec! {
            asset: Stocks,
            name: "ticker_snapshot",
            desc: "Single ticker snapshot (day, quote, trade)",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().ticker_snapshot(&a[0]),
        },
        // Top movers
        tui_spec! {
            asset: Stocks,
            name: "top_market_movers",
            desc: "Top 20 gainers or losers",
            args: [text("direction", "Direction (gainers or losers)", true)],
            run: |c, a| c.stocks().top_market_movers(&a[0]),
        },
        // Unified snapshot
        tui_spec! {
            asset: Stocks,
            name: "unified_snapshot",
            desc: "Unified snapshot across asset classes",
            args: [tickers("tickers", "Comma-separated tickers (e.g. AAPL,X:BTCUSD)", true)],
            run: |c, a| c.stocks().unified_snapshot(
                a[0].split(',').map(|s| s.trim()).collect::<Vec<_>>().as_slice()
            ),
        },
        // SMA
        tui_spec! {
            asset: Stocks,
            name: "sma",
            desc: "Simple moving average over a date range",
            args: [
                text("ticker", "Ticker symbol", true),
                text("timespan", "Timespan (day, hour, minute)", true),
                number("window", "Window size (e.g. 20)", true),
                text("series_type", "Series (close, open, high, low)", true),
                date("from", "Start date (YYYY-MM-DD)", true),
                date("to", "End date (YYYY-MM-DD)", true),
            ],
            run: |c, a| c.stocks().sma(
                &a[0], &a[1], a[2].parse().unwrap_or(20), &a[3], &a[4], &a[5]
            ),
        },
        // EMA
        tui_spec! {
            asset: Stocks,
            name: "ema",
            desc: "Exponential moving average over a date range",
            args: [
                text("ticker", "Ticker symbol", true),
                text("timespan", "Timespan (day, hour, minute)", true),
                number("window", "Window size (e.g. 50)", true),
                text("series_type", "Series (close, open, high, low)", true),
                date("from", "Start date (YYYY-MM-DD)", true),
                date("to", "End date (YYYY-MM-DD)", true),
            ],
            run: |c, a| c.stocks().ema(
                &a[0], &a[1], a[2].parse().unwrap_or(50), &a[3], &a[4], &a[5]
            ),
        },
        // RSI
        tui_spec! {
            asset: Stocks,
            name: "rsi",
            desc: "Relative strength index over a date range",
            args: [
                text("ticker", "Ticker symbol", true),
                text("timespan", "Timespan (day, hour, minute)", true),
                number("window", "Window size (e.g. 14)", true),
                text("series_type", "Series (close, open, high, low)", true),
                date("from", "Start date (YYYY-MM-DD)", true),
                date("to", "End date (YYYY-MM-DD)", true),
            ],
            run: |c, a| c.stocks().rsi(
                &a[0], &a[1], a[2].parse().unwrap_or(14), &a[3], &a[4], &a[5]
            ),
        },
        // MACD
        tui_spec! {
            asset: Stocks,
            name: "macd",
            desc: "MACD (moving average convergence/divergence)",
            args: [
                text("ticker", "Ticker symbol", true),
                text("timespan", "Timespan (day, hour, minute)", true),
                text("series_type", "Series (close, open, high, low)", true),
                date("from", "Start date (YYYY-MM-DD)", true),
                date("to", "End date (YYYY-MM-DD)", true),
            ],
            run: |c, a| c.stocks().macd(&a[0], &a[1], &a[2], &a[3], &a[4]),
        },
        // Last trade
        tui_spec! {
            asset: Stocks,
            name: "last_trade",
            desc: "Most recent trade for a ticker",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().last_trade(&a[0]),
        },
        // Last quote
        tui_spec! {
            asset: Stocks,
            name: "last_quote",
            desc: "Most recent NBBO quote for a ticker",
            args: [text("ticker", "Ticker symbol", true)],
            run: |c, a| c.stocks().last_quote(&a[0]),
        },
        // Trades (paginated)
        tui_spec! {
            asset: Stocks,
            name: "trades",
            desc: "Tick-level trades for a ticker in a time range",
            args: [
                text("ticker", "Ticker symbol", true),
                text("timestamp_gte", "Timestamp >= (ns or ISO)", false),
                text("timestamp_lte", "Timestamp <= (ns or ISO)", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.stocks().trades(
                &a[0],
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
            ),
        },
        // Quotes (paginated)
        tui_spec! {
            asset: Stocks,
            name: "quotes",
            desc: "NBBO quotes for a ticker in a time range",
            args: [
                text("ticker", "Ticker symbol", true),
                text("timestamp_gte", "Timestamp >= (ns or ISO)", false),
                text("timestamp_lte", "Timestamp <= (ns or ISO)", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.stocks().quotes(
                &a[0],
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
            ),
        },
    ]
}
