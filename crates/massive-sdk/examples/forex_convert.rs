//! Convert EUR to USD using the live forex rate.
//!
//! Run with: `cargo run --example forex_convert`

use massive_sdk::MassiveClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("MASSIVE_API_KEY")?;
    let client = MassiveClient::new(api_key);

    let conv = client
        .forex()
        .convert("EUR", "USD", Some(100.0), Some(4))
        .await?;

    println!(
        "{} {} = {} {}",
        conv.initial_amount, conv.from, conv.converted, conv.to
    );
    if let (Some(bid), Some(ask)) = (conv.last.bid, conv.last.ask) {
        println!("  last quote: bid={bid} ask={ask}");
    }

    Ok(())
}
