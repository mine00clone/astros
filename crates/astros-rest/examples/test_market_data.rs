//! Example: Test public market data endpoints
//!
//! Usage:
//!   cargo run -p astros-rest --example test_market_data

use anyhow::Result;
use astros_types::PairName;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());
    let api_key = std::env::var("ASTROS_API_KEY").unwrap_or_default();
    let api_secret = std::env::var("ASTROS_API_SECRET").unwrap_or_default();

    let pair = std::env::var("ASTROS_PAIR").unwrap_or_else(|_| "BTC-USD".to_string());
    let kline_period = std::env::var("ASTROS_KLINE_PERIOD").unwrap_or_else(|_| "1HOUR".to_string());

    let client = astros_rest::AstrosRestClient::new(base_url, api_key, api_secret, None);

    println!("🚀 Public Market Data Test");
    println!("Pair: {}", pair);
    println!("Kline period: {}", kline_period);
    println!();

    let pair_name = PairName::from(pair.as_str());

    let index_price = client.index_price(pair_name.clone()).await?;
    println!("Index price: {}", index_price.0);

    let mark_price = client.mark_price(pair_name.clone()).await?;
    println!("Mark price: {}", mark_price.0);

    let ticker = client.ticker_24hr(pair_name.clone()).await?;
    println!(
        "Ticker 24h: open={} close={} high={} low={} qty={} amount={}",
        ticker.open, ticker.close, ticker.high, ticker.low, ticker.quantity, ticker.amount
    );

    let trades = client.trades(pair_name.clone(), Some(5)).await?;
    println!("Trades: {}", trades.len());

    let depth = client.depth(pair_name.clone(), Some(5)).await?;
    println!("Depth: bids={} asks={}", depth.bids.len(), depth.asks.len());

    let kline = client.kline(pair_name.clone(), kline_period, None, Some(5)).await?;
    println!("Kline: {} items", kline.len());

    let oi = client.open_interest(pair_name.clone()).await?;
    println!("Open interest entries: {}", oi.len());

    let funding_current = client.funding_current(pair_name.clone()).await?;
    println!(
        "Funding current: rate={} next={}",
        funding_current.funding_rate, funding_current.next_settlement_time
    );

    let funding_history = client
        .funding_history(pair_name, None, None, None, Some(5))
        .await?;
    println!("Funding history: {}", funding_history.len());

    Ok(())
}
