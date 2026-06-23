//! Endpoint specs for the `partners` asset (14 specs: Benzinga, ETF Global, TMX).

use crate::tui::spec::{TuiSpec, date, text};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        // Benzinga (8)
        tui_spec! {
            asset: Partners,
            name: "benzinga_analyst_details",
            desc: "Benzinga: list of analysts",
            args: [
                text("analyst_id", "Analyst ID (optional)", false),
                text("firm_id", "Firm ID (optional)", false),
            ],
            run: |c, a| c.partners().benzinga().analyst_details(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_firm_details",
            desc: "Benzinga: list of analyst firms",
            args: [text("firm_id", "Firm ID (optional)", false)],
            run: |c, a| c.partners().benzinga().firm_details(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_analyst_insights",
            desc: "Benzinga: analyst insights (rating, rationale)",
            args: [text("ticker", "Ticker (optional)", false)],
            run: |c, a| c.partners().benzinga().analyst_insights(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_analyst_ratings",
            desc: "Benzinga: rating actions (upgrades, downgrades)",
            args: [text("ticker", "Ticker (optional)", false)],
            run: |c, a| c.partners().benzinga().analyst_ratings(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_bulls_bears_say",
            desc: "Benzinga: bull and bear case summaries",
            args: [text("ticker", "Ticker (optional)", false)],
            run: |c, a| c.partners().benzinga().bulls_bears_say(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_consensus_ratings",
            desc: "Benzinga: aggregated consensus ratings",
            args: [text("ticker", "Ticker (optional)", false)],
            run: |c, a| c.partners().benzinga().consensus_ratings(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_corporate_guidance",
            desc: "Benzinga: corporate earnings guidance",
            args: [text("ticker", "Ticker (optional)", false)],
            run: |c, a| c.partners().benzinga().corporate_guidance(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_earnings",
            desc: "Benzinga: historical and upcoming earnings",
            args: [
                text("ticker", "Ticker (optional)", false),
                date("date_gte", "Date >=", false),
                date("date_lte", "Date <=", false),
            ],
            run: |c, a| c.partners().benzinga().earnings(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "benzinga_news",
            desc: "Benzinga: real-time news",
            args: [
                text("ticker", "Ticker (optional)", false),
                date("published_gte", "Published >=", false),
                date("published_lte", "Published <=", false),
            ],
            run: |c, a| c.partners().benzinga().news(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
            ),
        },
        // ETF Global (5)
        tui_spec! {
            asset: Partners,
            name: "etf_analytics",
            desc: "ETF Global: analytics (expense ratio, returns, etc.)",
            args: [text("ticker", "ETF ticker (optional)", false)],
            run: |c, a| c.partners().etf_global().analytics(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "etf_constituents",
            desc: "ETF Global: holdings of an ETF",
            args: [text("etf_ticker", "ETF ticker (e.g. SPY)", true)],
            run: |c, a| c.partners().etf_global().constituents(&a[0]),
        },
        tui_spec! {
            asset: Partners,
            name: "etf_fund_flows",
            desc: "ETF Global: capital flows",
            args: [text("ticker", "ETF ticker (optional)", false)],
            run: |c, a| c.partners().etf_global().fund_flows(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "etf_profiles",
            desc: "ETF Global: profile (issuer, inception, etc.)",
            args: [text("ticker", "ETF ticker (optional)", false)],
            run: |c, a| c.partners().etf_global().profiles(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
        tui_spec! {
            asset: Partners,
            name: "etf_taxonomies",
            desc: "ETF Global: classification taxonomies",
            args: [],
            run: |c, _args| c.partners().etf_global().taxonomies(),
        },
        // TMX (1)
        tui_spec! {
            asset: Partners,
            name: "tmx_corporate_events",
            desc: "TMX: corporate events (earnings, dividends, etc.)",
            args: [
                text("ticker", "Ticker (optional)", false),
                text("event_type", "Event type (optional)", false),
                date("date_gte", "Date >=", false),
                date("date_lte", "Date <=", false),
            ],
            run: |c, a| c.partners().tmx().corporate_events(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                if a[3].is_empty() { None } else { Some(a[3].as_str()) },
            ),
        },
    ]
}
