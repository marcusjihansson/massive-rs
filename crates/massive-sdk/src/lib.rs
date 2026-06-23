//! # massive-sdk
//!
//! A Rust SDK for the [Massive.com](https://massive.com) REST API.
//!
//! Start with [`MassiveClient`] — every endpoint is reached through one of
//! the asset-specific sub-clients it returns: [`MassiveClient::stocks`],
//! [`MassiveClient::crypto`], [`MassiveClient::forex`], and so on.
//!
//! This crate is the **library** only: it has no CLI or TUI dependencies. The
//! companion `massive-cli` binary wraps it with a command-line interface and an
//! interactive terminal UI.
//!
//! ## Quick start
//!
//! ```no_run
//! use massive_sdk::MassiveClient;
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = MassiveClient::new(std::env::var("MASSIVE_API_KEY")?);
//! let bars = client
//!     .stocks()
//!     .aggregates("AAPL", 1, "day", "2024-01-01", "2024-12-31")
//!     .await?;
//! # let _ = bars;
//! # Ok(()) }
//! ```
//!
//! ## Known limitations
//!
//! - **WebSocket streaming is not yet implemented.** Only the REST API is
//!   covered; see the workspace [`ROADMAP.md`](https://github.com/anomalyco/massive-rs)
//!   for the planned streaming design.

pub mod client;
pub mod endpoints;
pub mod error;
pub mod models;
pub mod pager;
pub mod query;
pub mod types;

pub use client::MassiveClient;
pub use error::MassiveError;
pub use pager::{Paged, Pager};
pub use query::Query;
