//! Endpoint specs for the `futures` asset (10 specs).

use crate::tui::spec::{TuiSpec, flag, number, text};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        tui_spec! {
            asset: Futures,
            name: "aggregates",
            desc: "Aggregate bars for a futures contract",
            args: [
                text("ticker", "Futures ticker (e.g. ESZ24)", true),
                text("resolution", "Resolution (day, hour, minute)", true),
                text("window_start", "Window start (ns or ISO)", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.futures().aggregates(
                &a[0], &a[1],
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
            ),
        },
        tui_spec! {
            asset: Futures,
            name: "products",
            desc: "List of futures products",
            args: [text("exchange", "Exchange (optional)", false)],
            run: |c, a| c.futures().products(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Futures,
            name: "contracts",
            desc: "List of futures contracts (filtered by product)",
            args: [
                text("product_code", "Product code (e.g. ES)", false),
                flag("active", "Active only (true/false)", false),
            ],
            run: |c, a| c.futures().contracts(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { a[1].parse().ok() },
            ),
        },
        tui_spec! {
            asset: Futures,
            name: "exchanges",
            desc: "List of futures exchanges",
            args: [],
            run: |c, _args| c.futures().exchanges(),
        },
        tui_spec! {
            asset: Futures,
            name: "market_status",
            desc: "Current futures market status",
            args: [text("exchange", "Exchange (optional)", false)],
            run: |c, a| c.futures().market_status(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Futures,
            name: "schedules",
            desc: "Trading schedule for a product",
            args: [text("product_code", "Product code (e.g. ES)", true)],
            run: |c, a| c.futures().schedules(&a[0]),
        },
        tui_spec! {
            asset: Futures,
            name: "contract_snapshot",
            desc: "Snapshot of a single futures contract",
            args: [text("ticker", "Futures ticker (e.g. ESZ24)", true)],
            run: |c, a| c.futures().contract_snapshot(&a[0]),
        },
        tui_spec! {
            asset: Futures,
            name: "snapshots",
            desc: "List of futures contract snapshots (filtered by product/ticker)",
            args: [
                text("product_code", "Product code (e.g. ES)", false),
                text("ticker", "Futures ticker (e.g. ESZ24)", false),
                number("limit", "Max results", false),
                text("sort", "Sort columns (e.g. ticker.asc)", false),
            ],
            run: |c, a| c.futures().snapshots(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                a[2].parse().ok(),
                if a[3].is_empty() { None } else { Some(a[3].as_str()) },
            ),
        },
        tui_spec! {
            asset: Futures,
            name: "quotes",
            desc: "Quotes for a futures contract",
            args: [
                text("ticker", "Futures ticker", true),
                text("timestamp_gte", "Timestamp >=", false),
                text("timestamp_lte", "Timestamp <=", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.futures().quotes(
                &a[0],
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
            ),
        },
        tui_spec! {
            asset: Futures,
            name: "trades",
            desc: "Trades for a futures contract",
            args: [
                text("ticker", "Futures ticker", true),
                text("timestamp_gte", "Timestamp >=", false),
                text("timestamp_lte", "Timestamp <=", false),
                number("limit", "Max results", false),
            ],
            run: |c, a| c.futures().trades(
                &a[0],
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                a[3].parse().ok(),
            ),
        },
    ]
}
