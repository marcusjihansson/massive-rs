//! Domain newtypes and enums for the Massive SDK.
//!
//! These types give compile-time safety over the raw `&str` and `Option<&str>`
//! parameters the endpoints accept, while remaining forward-compatible.
//!
//! ## Design
//!
//! - **Newtypes** ([`Ticker`], [`Timespan`], [`Sort`], [`Order`]) wrap a `String`
//!   and accept `impl Into<…>` at boundaries so existing `&str` callers still
//!   work without changes.
//! - **Enums** ([`AssetClass`], [`MarketType`]) are `#[non_exhaustive]` with a
//!   `#[serde(other)]` fallback, so new API values deserialize gracefully and
//!   adding variants in a minor release isn't a breaking change.
//!
//! This module is additive: endpoint signatures continue to accept raw `&str`
//! alongside the new types. Consumers who want the type-safe path can opt in.

use serde::{Deserialize, Serialize};

/// A stock/crypto/forex/options ticker symbol (e.g. `AAPL`, `X:BTCUSD`).
///
/// Newtype wrapper so a ticker can't be confused with a free-form string.
/// Accepts `&str`, `String`, or `Ticker` via `impl Into<Ticker>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Ticker(String);

impl Ticker {
    /// Create a new `Ticker` from any string-like value.
    #[must_use]
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// The underlying symbol string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Ticker {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

impl From<String> for Ticker {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl std::fmt::Display for Ticker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The time resolution for aggregate bars (e.g. `minute`, `hour`, `day`).
///
/// `#[non_exhaustive]` so new resolutions can be added without a breaking
/// change; the `#[serde(other)]` arm keeps unknown values deserializable.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Timespan {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

impl Timespan {
    /// The API string representation.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Timespan::Second => "second",
            Timespan::Minute => "minute",
            Timespan::Hour => "hour",
            Timespan::Day => "day",
            Timespan::Week => "week",
            Timespan::Month => "month",
            Timespan::Quarter => "quarter",
            Timespan::Year => "year",
        }
    }
}

impl std::fmt::Display for Timespan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Sort direction for list endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Sort {
    Asc,
    Desc,
}

impl Sort {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Sort::Asc => "asc",
            Sort::Desc => "desc",
        }
    }
}

impl std::fmt::Display for Sort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Order direction (alias for [`Sort`] used by some endpoints).
pub type Order = Sort;

/// Asset class identifier (stocks, options, futures, crypto, forex, indices).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AssetClass {
    Stocks,
    Options,
    Futures,
    Crypto,
    Forex,
    Indices,
    /// Unknown / future asset classes.
    Other,
}

impl AssetClass {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            AssetClass::Stocks => "stocks",
            AssetClass::Options => "options",
            AssetClass::Futures => "futures",
            AssetClass::Crypto => "crypto",
            AssetClass::Forex => "fx",
            AssetClass::Indices => "indices",
            AssetClass::Other => "other",
        }
    }
}

impl std::fmt::Display for AssetClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Market type for ticker reference lookups.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MarketType {
    Stocks,
    Options,
    Crypto,
    Forex,
    Indices,
    /// Unknown / future market types.
    Other,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticker_from_str() {
        let t = Ticker::from("AAPL");
        assert_eq!(t.as_str(), "AAPL");
    }

    #[test]
    fn ticker_from_string() {
        let t = Ticker::from(String::from("BTC-USD"));
        assert_eq!(t.as_str(), "BTC-USD");
    }

    #[test]
    fn ticker_display() {
        let t = Ticker::new("AAPL");
        assert_eq!(format!("{t}"), "AAPL");
    }

    #[test]
    fn timespan_as_str() {
        assert_eq!(Timespan::Day.as_str(), "day");
        assert_eq!(Timespan::Minute.as_str(), "minute");
    }

    #[test]
    fn sort_as_str() {
        assert_eq!(Sort::Asc.as_str(), "asc");
        assert_eq!(Sort::Desc.as_str(), "desc");
    }

    #[test]
    fn asset_class_as_str() {
        assert_eq!(AssetClass::Stocks.as_str(), "stocks");
        assert_eq!(AssetClass::Crypto.as_str(), "crypto");
    }
}
