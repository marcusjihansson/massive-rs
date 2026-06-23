//! `tui_spec!` — the macro that generates one spec builder function per
//! endpoint.
//!
//! Usage:
//! ```ignore
//! tui_spec! {
//!     asset: Stocks,
//!     name: "aggregates",
//!     desc: "OHLC bars for a date range",
//!     args: [
//!         text("symbol", "Ticker symbol", true),
//!         number("multiplier", "Bar size", true),
//!         text("timespan", "Timespan", true),
//!         text("from", "Start date", true),
//!         text("to", "End date", true),
//!     ],
//!     run: |client, args| client.stocks().aggregates(
//!         &args[0], args[1].parse().unwrap_or(1), &args[2], &args[3], &args[4]
//!     ),
//! }
//! ```
//!
//! Each invocation expands to a function with a unique name
//! (`__tui_spec_<sanitized_name>`) that returns a fully-typed
//! `TuiSpec`. The registry collects those into one `Vec<TuiSpec>`.

#[macro_export]
macro_rules! tui_spec {
    (
        asset: $asset:ident,
        name: $name:literal,
        desc: $desc:literal,
        args: [ $($args:expr),* $(,)? ],
        run: |$client:ident, $argv:ident| $body:expr $(,)?
    ) => {{
        fn __tui_spec(
            $client: ::std::sync::Arc<::massive_sdk::MassiveClient>,
            $argv: Vec<String>,
        ) -> $crate::tui::spec::BoxedRun {
            use std::boxed::Box;
            Box::pin(async move {
                let result = $body.await?;
                let boxed: ::std::boxed::Box<dyn ::std::any::Any + Send> = Box::new(result);
                Ok(boxed)
            })
        }

        $crate::tui::spec::TuiSpec {
            asset: $crate::tui::spec::AssetId::$asset,
            name: $name,
            description: $desc,
            args: {
                const ARGS: &[$crate::tui::spec::ArgSpec] = &[ $($args),* ];
                ARGS
            },
            run: __tui_spec,
        }
    }};
}
