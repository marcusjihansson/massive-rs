# massive-sdk

[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../../LICENSE-MIT)

Async Rust SDK for the [Massive.com](https://massive.com) REST API (formerly Polygon). Covers stocks, options, futures, crypto, forex, indices, economy, alternative data, and partner data sources.

## Quick start

```rust
use massive_sdk::MassiveClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = MassiveClient::new(std::env::var("MASSIVE_API_KEY")?);

    let bars = client
        .stocks()
        .aggregates("AAPL", 1, "day", "2025-01-01", "2025-12-31")
        .await?;

    for bar in bars.results.unwrap_or_default() {
        println!("close={:?} volume={:?}", bar.close, bar.volume);
    }

    Ok(())
}
```

## Installation

```toml
[dependencies]
massive-sdk = { git = "https://github.com/marcusjihansson/massive-rs" }
```

## Feature flags

By default all asset classes are enabled. Slim the build by disabling the ones you don't need:

```toml
massive-sdk = { git = "https://github.com/marcusjihansson/massive-rs", default-features = false, features = ["stocks", "crypto"] }
```

| Feature | Asset class |
|---|---|
| `stocks` | Stocks |
| `options` | Options |
| `futures` | Futures |
| `crypto` | Crypto |
| `forex` | Forex |
| `indices` | Indices |
| `economy` | Economic indicators |
| `full` | All of the above |
| `retry` | Opt-in retry layer for HTTP 429 / 5xx |
| `decimal` | Reserved for future decimal price support |

## Documentation

- [Workspace README](../../README.md)
- Generate local API docs with `cargo doc -p massive-sdk --open`

## Testing

```sh
cargo test -p massive-sdk
```

Tests use `wiremock` and do **not** require a live API key.

## License

MIT. See [LICENSE-MIT](../../LICENSE-MIT).
