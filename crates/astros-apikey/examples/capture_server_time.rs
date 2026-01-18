//! Example: Capture raw API response for server time endpoint
//!
//! Usage:
//!   cargo run --example capture_server_time

use anyhow::Result;
use std::fs;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());

    println!("🔍 Capturing raw API response for /api/third/info/time");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let client = reqwest::Client::new();
    let url = format!("{}/api/third/info/time", base_url);

    println!("🌐 Sending GET request to: {}", url);

    let response = client.get(&url).send().await?;

    let status = response.status();
    let headers = response.headers().clone();
    let body = response.text().await?;

    println!("\n📥 Raw Response:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Status: {}", status);
    println!("\nHeaders:");
    for (name, value) in headers.iter() {
        println!("  {}: {}", name, value.to_str().unwrap_or("<binary>"));
    }
    println!("\nBody:");
    println!("{}", body);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // Save to file
    let timestamp_str = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!(
        "crates/astros-apikey/tests/raw_responses/server_time_{}.json",
        timestamp_str
    );

    let output = serde_json::json!({
        "endpoint": url,
        "timestamp": timestamp_str.to_string(),
        "response": {
            "status": status.as_u16(),
            "headers": headers.iter()
                .map(|(k, v)| (k.as_str(), v.to_str().unwrap_or("<binary>")))
                .collect::<Vec<_>>(),
            "body": body,
        }
    });

    fs::write(&filename, serde_json::to_string_pretty(&output)?)?;
    println!("\n💾 Raw response saved to: {}", filename);
    println!("   Please inspect this file before implementing parsing logic!");

    Ok(())
}
