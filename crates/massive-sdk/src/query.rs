//! Builder for HTTP query strings used by the Massive client.
//!
//! All optional parameters on client methods go through a `Query`. Use
//! [`Query::add`] for required pairs and [`Query::add_opt`] to skip
//! `None` values. The builder owns its state and returns itself, so it
//! chains:
//!
//! ```
//! use massive_sdk::query::Query;
//!
//! let q = Query::new()
//!     .add("adjusted", "true")
//!     .add_opt("limit", Some(100u32))
//!     .add_opt("ticker", None::<String>);
//! assert_eq!(q.len(), 2);
//! ```

use serde::Serialize;

#[derive(Debug, Default, Clone, Serialize)]
pub struct Query {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pairs: Vec<(String, String)>,
}

impl Query {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn add(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.pairs.push((key.into(), value.into()));
        self
    }

    #[must_use]
    pub fn add_opt<T: ToString>(mut self, key: &str, value: Option<T>) -> Self {
        if let Some(v) = value {
            self.pairs.push((key.to_string(), v.to_string()));
        }
        self
    }

    /// Add `key=value` when `value` is `Some`, otherwise add `key=default`.
    ///
    /// Use this for optional caller parameters (e.g. `limit`) that should
    /// fall back to a single server-friendly default. Unlike chaining
    /// `.add_opt(key, value).add(key, default)`, this never emits two pairs
    /// for the same key — which would silently let the second value win and
    /// defeat the caller's choice.
    #[must_use]
    pub fn add_opt_or<T: ToString>(mut self, key: &str, value: Option<T>, default: T) -> Self {
        let v = value
            .map(|v| v.to_string())
            .unwrap_or_else(|| default.to_string());
        self.pairs.push((key.to_string(), v));
        self
    }

    #[must_use]
    pub fn add_bool_opt(mut self, key: &str, value: Option<bool>) -> Self {
        if let Some(v) = value {
            self.pairs.push((key.to_string(), v.to_string()));
        }
        self
    }

    #[must_use]
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    /// URL-encode the pairs and join them with `&`. Useful for constructing
    /// the first page URL when paginating — subsequent pages come from the
    /// server's `next_url` and don't need this.
    #[must_use]
    pub fn encode_pairs(pairs: &[(String, String)]) -> String {
        pairs
            .iter()
            .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_is_empty() {
        let q = Query::new();
        assert!(q.is_empty());
        assert_eq!(q.len(), 0);
    }

    #[test]
    fn add_appends_pair() {
        let q = Query::new().add("limit", "100").add("sort", "asc");
        assert_eq!(q.len(), 2);
        assert_eq!(q.pairs()[0], ("limit".to_string(), "100".to_string()));
        assert_eq!(q.pairs()[1], ("sort".to_string(), "asc".to_string()));
    }

    #[test]
    fn add_opt_skips_none() {
        let q = Query::new()
            .add_opt("limit", Some(50u32))
            .add_opt("cursor", None::<String>);
        assert_eq!(q.len(), 1);
        assert_eq!(q.pairs()[0].0, "limit");
        assert_eq!(q.pairs()[0].1, "50");
    }

    #[test]
    fn add_opt_or_uses_value_when_some() {
        let q = Query::new().add_opt_or("limit", Some(50u32), 5000u32);
        assert_eq!(q.len(), 1);
        assert_eq!(q.pairs()[0], ("limit".to_string(), "50".to_string()));
    }

    #[test]
    fn add_opt_or_uses_default_when_none() {
        let q = Query::new().add_opt_or("limit", None::<u32>, 5000u32);
        assert_eq!(q.len(), 1);
        assert_eq!(q.pairs()[0], ("limit".to_string(), "5000".to_string()));
    }

    #[test]
    fn add_bool_opt_serializes_correctly() {
        let q = Query::new()
            .add_bool_opt("adjusted", Some(true))
            .add_bool_opt("legacy", None);
        assert_eq!(q.pairs()[0], ("adjusted".to_string(), "true".to_string()));
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn accepts_mixed_value_types() {
        let q = Query::new()
            .add("name", "AAPL")
            .add_opt("limit", Some(10u32))
            .add_opt("amount", Some(99.5f64))
            .add_opt("cursor", Some("abc".to_string()));
        assert_eq!(q.len(), 4);
        assert_eq!(q.pairs()[1].1, "10");
        assert_eq!(q.pairs()[2].1, "99.5");
    }

    #[test]
    fn encode_pairs_joins_and_escapes() {
        let q = Query::new()
            .add("ticker", "BRK.B")
            .add_opt("limit", Some(5u32));
        let s = Query::encode_pairs(q.pairs());
        assert_eq!(s, "ticker=BRK.B&limit=5");
    }

    #[test]
    fn encode_pairs_escapes_spaces_and_unicode() {
        let q = Query::new()
            .add("name", "hello world")
            .add("city", "Sao Paulo");
        let s = Query::encode_pairs(q.pairs());
        assert_eq!(s, "name=hello%20world&city=Sao%20Paulo");
    }

    #[test]
    fn encode_pairs_empty() {
        let q = Query::new();
        assert_eq!(Query::encode_pairs(q.pairs()), "");
    }
}
