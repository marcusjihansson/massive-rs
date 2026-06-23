//! Endpoint specs for the `indices` asset (14 specs).

use crate::tui::spec::{TuiSpec, date, number, text, tickers};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        tui_spec! {
            asset: Indices,
            name: "ticker",
            desc: "Index ticker overview",
            args: [text("symbol", "Index ticker (e.g. I:SPX)", true)],
            run: |c, a| c.indices().ticker(&a[0]),
        },
        tui_spec! {
            asset: Indices,
            name: "aggregates",
            desc: "OHLC bars for an index",
            args: [
                text("symbol", "Index ticker", true),
                number("multiplier", "Bar size", true),
                text("timespan", "Timespan", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.indices().aggregates(&a[0], a[1].parse().unwrap_or(1), &a[2], &a[3], &a[4]),
        },
        tui_spec! {
            asset: Indices,
            name: "all_tickers",
            desc: "All index tickers (paginated)",
            args: [],
            run: |c, _args| c.indices().all_tickers(),
        },
        tui_spec! {
            asset: Indices,
            name: "previous_day",
            desc: "Previous day bar for an index",
            args: [text("symbol", "Index ticker", true)],
            run: |c, a| c.indices().previous_day(&a[0]),
        },
        tui_spec! {
            asset: Indices,
            name: "daily_ticker_summary",
            desc: "Daily summary for an index",
            args: [
                text("symbol", "Index ticker", true),
                date("date", "Trading date", true),
            ],
            run: |c, a| c.indices().daily_ticker_summary(&a[0], &a[1]),
        },
        tui_spec! {
            asset: Indices,
            name: "market_holidays",
            desc: "Upcoming index market holidays",
            args: [],
            run: |c, _args| c.indices().market_holidays(),
        },
        tui_spec! {
            asset: Indices,
            name: "market_status",
            desc: "Current index market status",
            args: [],
            run: |c, _args| c.indices().market_status(),
        },
        tui_spec! {
            asset: Indices,
            name: "snapshot",
            desc: "Snapshot of one or more indices",
            args: [tickers("tickers", "Comma-separated index tickers", true)],
            run: |c, a| c.indices().snapshot(
                a[0].split(',').map(|s| s.trim()).collect::<Vec<_>>().as_slice()
            ),
        },
        tui_spec! {
            asset: Indices,
            name: "unified_snapshot",
            desc: "Unified snapshot across asset classes",
            args: [tickers("tickers", "Comma-separated tickers", true)],
            run: |c, a| c.indices().unified_snapshot(
                a[0].split(',').map(|s| s.trim()).collect::<Vec<_>>().as_slice()
            ),
        },
        tui_spec! {
            asset: Indices,
            name: "sma",
            desc: "Simple moving average",
            args: [
                text("ticker", "Index ticker", true),
                text("timespan", "Timespan", true),
                number("window", "Window size", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.indices().sma(&a[0], &a[1], a[2].parse().unwrap_or(20), &a[3], &a[4], &a[5]),
        },
        tui_spec! {
            asset: Indices,
            name: "ema",
            desc: "Exponential moving average",
            args: [
                text("ticker", "Index ticker", true),
                text("timespan", "Timespan", true),
                number("window", "Window size", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.indices().ema(&a[0], &a[1], a[2].parse().unwrap_or(50), &a[3], &a[4], &a[5]),
        },
        tui_spec! {
            asset: Indices,
            name: "rsi",
            desc: "Relative strength index",
            args: [
                text("ticker", "Index ticker", true),
                text("timespan", "Timespan", true),
                number("window", "Window size", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.indices().rsi(&a[0], &a[1], a[2].parse().unwrap_or(14), &a[3], &a[4], &a[5]),
        },
        tui_spec! {
            asset: Indices,
            name: "macd",
            desc: "MACD",
            args: [
                text("ticker", "Index ticker", true),
                text("timespan", "Timespan", true),
                text("series_type", "Series", true),
                date("from", "Start date", true),
                date("to", "End date", true),
            ],
            run: |c, a| c.indices().macd(&a[0], &a[1], &a[2], &a[3], &a[4]),
        },
    ]
}
