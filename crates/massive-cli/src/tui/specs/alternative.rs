//! Endpoint specs for the `alternative` asset (2 specs, Fable Data).

use crate::tui::spec::{TuiSpec, date, text};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        tui_spec! {
            asset: Alternative,
            name: "merchant_aggregates",
            desc: "Aggregated European consumer spending (Fable Data)",
            args: [
                text("ticker", "Listed parent ticker (optional)", false),
                text("sector", "Sector (optional)", false),
                text("country", "Country code (optional)", false),
                date("period_gte", "Period >=", false),
                date("period_lte", "Period <=", false),
            ],
            run: |c, a| c.alternative().merchant_aggregates(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) },
                if a[1].is_empty() { None } else { Some(a[1].as_str()) },
                if a[2].is_empty() { None } else { Some(a[2].as_str()) },
                if a[3].is_empty() { None } else { Some(a[3].as_str()) },
                if a[4].is_empty() { None } else { Some(a[4].as_str()) },
            ),
        },
        tui_spec! {
            asset: Alternative,
            name: "merchant_hierarchy",
            desc: "Merchant-to-parent-company hierarchy",
            args: [text("sector", "Sector (optional)", false)],
            run: |c, a| c.alternative().merchant_hierarchy(
                if a[0].is_empty() { None } else { Some(a[0].as_str()) }
            ),
        },
    ]
}
