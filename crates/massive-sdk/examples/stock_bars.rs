//! Fetch aggregate OHLC bars for a stock.
//!
//! Run with: `cargo run --example stock_bars`

use massive_sdk::MassiveClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("MASSIVE_API_KEY")?;
    let client = MassiveClient::new(api_key);

    let bars = client
        .stocks()
        .aggregates("AAPL", 1, "day", "2024-01-09", "2024-01-19")
        .await?;

    println!("ticker={} count={}", bars.ticker, bars.results_count);
    for bar in bars.results.unwrap_or_default() {
        let date = chrono::DateTime::from_timestamp_millis(bar.timestamp)
            .map(|dt| dt.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        println!(
            "  {date}  open={:?}  high={:?}  low={:?}  close={:?}  volume={:?}",
            bar.open, bar.high, bar.low, bar.close, bar.volume
        );
    }

    Ok(())
}
