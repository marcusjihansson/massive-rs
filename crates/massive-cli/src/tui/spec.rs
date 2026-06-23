//! The `TuiSpec` abstraction: one entry per SDK endpoint that the TUI can call.
//!
//! Each spec is a `const TuiSpec` value: it names the endpoint, lists the
//! arguments the form should prompt for, and holds a boxed `run` closure
//! that calls the underlying SDK method. The `TuiSpec` is type-erased so
//! a single `Vec<TuiSpec>` can hold specs for all 130 endpoints.

use massive_sdk::error::MassiveError;
use std::any::Any;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Which asset client the endpoint lives on.
///
/// `#[non_exhaustive]` so adding a new asset class in a minor release isn't a
/// breaking change for `match` arms (F15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AssetId {
    Stocks,
    Options,
    Futures,
    Crypto,
    Forex,
    Indices,
    Economy,
    Alternative,
    Partners,
}

impl AssetId {
    pub const ALL: &'static [AssetId] = &[
        AssetId::Stocks,
        AssetId::Options,
        AssetId::Futures,
        AssetId::Crypto,
        AssetId::Forex,
        AssetId::Indices,
        AssetId::Economy,
        AssetId::Alternative,
        AssetId::Partners,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AssetId::Stocks => "stocks",
            AssetId::Options => "options",
            AssetId::Futures => "futures",
            AssetId::Crypto => "crypto",
            AssetId::Forex => "forex",
            AssetId::Indices => "indices",
            AssetId::Economy => "economy",
            AssetId::Alternative => "alternative",
            AssetId::Partners => "partners",
        }
    }
}

/// The kind of input to render for an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    /// Free-form text.
    Text,
    /// Integer or float.
    Number,
    /// Date in `YYYY-MM-DD` format.
    Date,
    /// `true` or `false` (typed by the user).
    Bool,
    /// Comma-separated list of tickers.
    TickerList,
}

/// A single argument field in the args form.
#[derive(Debug, Clone, Copy)]
pub struct ArgSpec {
    // The machine name for the arg; currently the form renders `label`, but the
    // name is retained for future structured output (e.g. --output json).
    #[allow(dead_code)]
    pub name: &'static str,
    pub label: &'static str,
    pub required: bool,
    pub kind: ArgKind,
}

/// Helper to declare a required text arg.
pub const fn text(name: &'static str, label: &'static str, required: bool) -> ArgSpec {
    ArgSpec {
        name,
        label,
        required,
        kind: ArgKind::Text,
    }
}

/// Helper to declare a required number arg.
pub const fn number(name: &'static str, label: &'static str, required: bool) -> ArgSpec {
    ArgSpec {
        name,
        label,
        required,
        kind: ArgKind::Number,
    }
}

/// Helper to declare a date arg.
pub const fn date(name: &'static str, label: &'static str, required: bool) -> ArgSpec {
    ArgSpec {
        name,
        label,
        required,
        kind: ArgKind::Date,
    }
}

/// Helper to declare a bool arg.
pub const fn flag(name: &'static str, label: &'static str, required: bool) -> ArgSpec {
    ArgSpec {
        name,
        label,
        required,
        kind: ArgKind::Bool,
    }
}

/// Helper to declare a comma-separated ticker list.
pub const fn tickers(name: &'static str, label: &'static str, required: bool) -> ArgSpec {
    ArgSpec {
        name,
        label,
        required,
        kind: ArgKind::TickerList,
    }
}

/// The boxed future returned by every spec's `run` closure. The args
/// are owned and the client is taken by value (as an `Arc`), so the
/// future can clone the `Arc` into itself and be fully `'static`.
pub type BoxedRun = Pin<Box<dyn Future<Output = Result<Box<dyn Any + Send>, MassiveError>> + Send>>;

/// A type-erased description of one TUI-callable endpoint.
#[derive(Clone)]
pub struct TuiSpec {
    pub asset: AssetId,
    pub name: &'static str,
    pub description: &'static str,
    pub args: &'static [ArgSpec],
    pub run: fn(Arc<massive_sdk::client::MassiveClient>, Vec<String>) -> BoxedRun,
}

/// Global registry of every spec the TUI knows about. Built lazily on
/// first access; cheap to clone an `Arc` out of if we ever need one.
pub fn registry() -> Vec<TuiSpec> {
    super::specs::build_registry()
}
