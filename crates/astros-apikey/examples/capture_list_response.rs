//! Example: Capture raw API response for apikey/list endpoint
//!
//! Usage:
//!   cargo run --example capture_list_response

use anyhow::{Context, Result};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let private_key = std::env::var("SUI_PRIVATE_KEY")
        .context("SUI_PRIVATE_KEY not found in .env")?;
    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());

    println!("🔍 Capturing raw API response for /api/contract-sub-provider/user/apikey/list");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let sui = astros_sui::SuiEd25519::from_private_key_str(&private_key)?;
    println!("✅ Sui wallet: {}", sui.address);

    // Get server time
    let client = reqwest::Client::new();
    let time_url = format!("{}/api/third/info/time", base_url);
    let time_response = client.get(&time_url).send().await?;
    let time_body = time_response.text().await?;

    let timestamp: i64 = if let Ok(val) = serde_json::from_str::<serde_json::Value>(&time_body) {
        val["data"].as_i64().unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64
        })
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    };

    // Create and sign message
    let message = astros_sui::msg_list_api_keys(timestamp);
    let signature = sui.sign_personal_message_base64(&message)?;

    println!("\n📝 Signed message:\n{}", message);
    println!("\n🔐 Signature: {}", signature);

    let request_body = serde_json::json!({
        "address": sui.address,
        "timestamp": timestamp,
        "signature": signature,
    });

    println!("\n📤 Request body:");
    println!("{}", serde_json::to_string_pretty(&request_body)?);

    // Send request
    let list_url = format!("{}/api/contract-sub-provider/user/apikey/list", base_url);
    println!("\n🌐 Sending request to: {}", list_url);

    let response = client.post(&list_url).json(&request_body).send().await?;

    let status = response.status();
    let headers = response.headers().clone();
    let body = response.text().await?;

    println!("\n📥 Raw Response:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Status: {}", status);
    println!("\nBody:");
    println!("{}", body);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // Save to file
    let timestamp_str = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!(
        "crates/astros-apikey/tests/raw_responses/list_{}.json",
        timestamp_str
    );

    let output = serde_json::json!({
        "endpoint": list_url,
        "timestamp": timestamp_str.to_string(),
        "request": request_body,
        "response": {
            "status": status.as_u16(),
            "body": body,
        }
    });

    fs::write(&filename, serde_json::to_string_pretty(&output)?)?;
    println!("\n💾 Raw response saved to: {}", filename);

    Ok(())
}
