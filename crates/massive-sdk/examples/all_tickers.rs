//! Walk a paginated endpoint end-to-end: list all U.S. tickers.
//!
//! Run with: `cargo run --example all_tickers`
//!
//! Note: there are ~10,000 tickers in the result, so the printed list is
//! truncated for readability. The `Pager` follows every page automatically.

use massive_sdk::MassiveClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("MASSIVE_API_KEY")?;
    let client = MassiveClient::new(api_key);

    let tickers = client.stocks().all_tickers().await?;
    println!("got {} tickers", tickers.len());
    for t in tickers.iter().take(10) {
        println!(
            "  {} - {}",
            t.ticker,
            t.name.as_deref().unwrap_or("(no name)")
        );
    }

    Ok(())
}
