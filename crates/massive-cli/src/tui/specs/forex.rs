//! Endpoint specs for the `forex` asset (16 specs).

use crate::tui::spec::{TuiSpec, date, number, text, tickers};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        tui_spec! {
            asset: Forex,
            name: "aggregates",
            desc: "OHLC bars for a forex pair",
            args: [
                text("symbol", "Forex pair (e.g. C:EURUSD)", true),
                number("multiplier", "Bar size", true),
                text("timespan", "Timespan", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.forex().aggregates(&a[0], a[1].parse().unwrap_or(1), &a[2], &a[3], &a[4]),
        },
        tui_spec! {
            asset: Forex,
            name: "convert",
            desc: "Convert one currency to another",
            args: [
                text("from", "From currency (e.g. EUR)", true),
                text("to", "To currency (e.g. USD)", true),
                number("amount", "Amount (default 1)", false),
                number("precision", "Decimal precision (default 4)", false),
            ],
            run: |c, a| c.forex().convert(&a[0], &a[1], a[2].parse().ok(), a[3].parse().ok()),
        },
        tui_spec! {
            asset: Forex,
            name: "previous_day",
            desc: "Previous day bar for a forex pair",
            args: [text("symbol", "Forex pair", true)],
            run: |c, a| c.forex().previous_day(&a[0]),
        },
        tui_spec! {
            asset: Forex,
            name: "daily_market_summary",
            desc: "Daily summary for all forex pairs",
            args: [date("date", "Trading date", true)],
            run: |c, a| c.forex().daily_market_summary(&a[0]),
        },
        tui_spec! {
            asset: Forex,
            name: "daily_ticker_summary",
            desc: "Daily summary for a forex pair",
            args: [
                text("symbol", "Forex pair", true),
                date("date", "Trading date", true),
            ],
            run: |c, a| c.forex().daily_ticker_summary(&a[0], &a[1]),
        },
        tui_spec! {
            asset: Forex,
            name: "exchanges",
            desc: "List of forex exchanges",
            args: [],
            run: |c, _args| c.forex().exchanges(),
        },
        tui_spec! {
            asset: Forex,
            name: "market_holidays",
            desc: "Upcoming forex market holidays",
            args: [],
            run: |c, _args| c.forex().market_holidays(),
        },
        tui_spec! {
            asset: Forex,
            name: "market_status",
            desc: "Current forex market status",
            args: [],
            run: |c, _args| c.forex().market_status(),
        },
        tui_spec! {
            asset: Forex,
            name: "condition_codes",
            desc: "Forex condition codes",
            args: [],
            run: |c, _args| c.forex().condition_codes(),
        },
        tui_spec! {
            asset: Forex,
            name: "ticker",
            desc: "Forex ticker overview",
            args: [text("symbol", "Forex pair", true)],
            run: |c, a| c.forex().ticker(&a[0]),
        },
        tui_spec! {
            asset: Forex,
            name: "all_tickers",
            desc: "All forex tickers (paginated)",
            args: [],
            run: |c, _args| c.forex().all_tickers(),
        },
        tui_spec! {
            asset: Forex,
            name: "full_market_snapshot",
            desc: "Snapshot of the entire forex market",
            args: [],
            run: |c, _args| c.forex().full_market_snapshot(),
        },
        tui_spec! {
            asset: Forex,
            name: "ticker_snapshot",
            desc: "Single forex pair snapshot",
            args: [text("ticker", "Forex pair", true)],
            run: |c, a| c.forex().ticker_snapshot(&a[0]),
        },
        tui_spec! {
            asset: Forex,
            name: "top_market_movers",
            desc: "Top gainers/losers in forex",
            args: [text("direction", "Direction (gainers/losers)", true)],
            run: |c, a| c.forex().top_market_movers(&a[0]),
        },
        tui_spec! {
            asset: Forex,
            name: "unified_snapshot",
            desc: "Unified snapshot across asset classes",
            args: [tickers("tickers", "Comma-separated tickers", true)],
            run: |c, a| c.forex().unified_snapshot(
                a[0].split(',').map(|s| s.trim()).collect::<Vec<_>>().as_slice()
            ),
        },
        tui_spec! {
            asset: Forex,
            name: "sma",
            desc: "Simple moving average",
            args: [
                text("ticker", "Forex pair", true),
                text("timespan", "Timespan", true),
                number("window", "Window size", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.forex().sma(&a[0], &a[1], a[2].parse().unwrap_or(20), &a[3], &a[4], &a[5]),
        },
        tui_spec! {
            asset: Forex,
            name: "ema",
            desc: "Exponential moving average",
            args: [
                text("ticker", "Forex pair", true),
                text("timespan", "Timespan", true),
                number("window", "Window size", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.forex().ema(&a[0], &a[1], a[2].parse().unwrap_or(50), &a[3], &a[4], &a[5]),
        },
        tui_spec! {
            asset: Forex,
            name: "rsi",
            desc: "Relative strength index",
            args: [
                text("ticker", "Forex pair", true),
                text("timespan", "Timespan", true),
                number("window", "Window size", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.forex().rsi(&a[0], &a[1], a[2].parse().unwrap_or(14), &a[3], &a[4], &a[5]),
        },
        tui_spec! {
            asset: Forex,
            name: "macd",
            desc: "MACD",
            args: [
                text("ticker", "Forex pair", true),
                text("timespan", "Timespan", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.forex().macd(&a[0], &a[1], &a[2], &a[3], &a[4]),
        },
        tui_spec! {
            asset: Forex,
            name: "last_quote",
            desc: "Most recent quote for a forex pair",
            args: [text("ticker", "Forex pair", true)],
            run: |c, a| c.forex().last_quote(&a[0]),
        },
        tui_spec! {
            asset: Forex,
            name: "quotes",
            desc: "Quotes for a forex pair",
            args: [
                text("ticker", "Forex pair", true),
                text("timestamp_gte", "Timestamp >=", false),
                text("timestamp_lte", "Timestamp <=", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.forex().quotes(
                &a[0],
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
            ),
        },
    ]
}
