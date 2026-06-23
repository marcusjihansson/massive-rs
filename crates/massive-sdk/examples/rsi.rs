//! Compute the 14-period RSI for a stock and print the latest value.
//!
//! Run with: `cargo run --example rsi`

use massive_sdk::MassiveClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("MASSIVE_API_KEY")?;
    let client = MassiveClient::new(api_key);

    let res = client
        .stocks()
        .rsi("AAPL", "day", 14, "close", "2024-01-01", "2024-12-31")
        .await?;

    if let Some(result) = res.results {
        if let Some(latest) = result.values.last() {
            println!("latest 14-day RSI: {:?}", latest.value);
        } else {
            println!("no RSI values returned");
        }
    }

    Ok(())
}
