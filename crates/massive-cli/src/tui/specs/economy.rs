//! Endpoint specs for the `economy` asset (4 specs).

use crate::tui::spec::{TuiSpec, date, number, text};
use crate::tui_spec;

pub fn build() -> Vec<TuiSpec> {
    vec![
        tui_spec! {
            asset: Economy,
            name: "inflation",
            desc: "Inflation data (CPI, PCE, core)",
            args: [
                number("limit", "Max results", false),
                text("sort", "Sort (asc/desc)", false),
            ],
            run: |c, a| c.economic_indicators().inflation(a[0].parse().ok(), if a[1].is_empty() { None } else { Some(a[1].as_str()) }),
        },
        tui_spec! {
            asset: Economy,
            name: "inflation_expectations",
            desc: "Inflation expectations surveys",
            args: [number("limit", "Max results", false)],
            run: |c, a| c.economic_indicators().inflation_expectations(a[0].parse().ok()),
        },
        tui_spec! {
            asset: Economy,
            name: "labor_market",
            desc: "Labor market indicators (unemployment, etc.)",
            args: [number("limit", "Max results", false)],
            run: |c, a| c.economic_indicators().labor_market(a[0].parse().ok()),
        },
        tui_spec! {
            asset: Economy,
            name: "treasury_yields",
            desc: "U.S. Treasury yields for a date",
            args: [date("date", "Date (optional)", false)],
            run: |c, a| c.economic_indicators().treasury_yields(if a[0].is_empty() { None } else { Some(a[0].as_str()) }),
        },
    ]
}
