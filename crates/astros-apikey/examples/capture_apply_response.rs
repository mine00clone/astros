//! Example: Capture raw API response for apikey/apply endpoint
//!
//! This example fetches the real API response and saves it to a file
//! for inspection before implementing parsing logic.
//!
//! Usage:
//!   cargo run --example capture_apply_response

use anyhow::{Context, Result};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    // 1. Load environment variables
    let private_key = std::env::var("SUI_PRIVATE_KEY")
        .context("SUI_PRIVATE_KEY not found in .env")?;
    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());

    println!("🔍 Capturing raw API response for /api/contract-sub-provider/user/apikey/apply");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // 2. Initialize Sui wallet
    let sui = astros_sui::SuiEd25519::from_private_key_str(&private_key)?;
    println!("✅ Sui wallet initialized");
    println!("   Address: {}", sui.address);

    // 3. Get server time
    let client = reqwest::Client::new();
    let time_url = format!("{}/api/third/info/time", base_url);

    let time_response = client.get(&time_url).send().await?;
    let time_status = time_response.status();
    let time_body = time_response.text().await?;

    println!("\n📡 Server time response (HTTP {}):", time_status);
    println!("{}", time_body);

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

    println!("   Using timestamp: {}", timestamp);

    // 4. Create and sign message
    let label = "test-capture-response";
    let message = astros_sui::msg_create_api_key(label, timestamp);
    let signature = sui.sign_personal_message_base64(&message)?;

    println!("\n📝 Signed message:");
    println!("{}", message);
    println!("\n🔐 Signature:");
    println!("{}", signature);

    // 5. Build request
    let request_body = serde_json::json!({
        "address": sui.address,
        "label": label,
        "timestamp": timestamp,
        "signature": signature,
    });

    println!("\n📤 Request body:");
    println!("{}", serde_json::to_string_pretty(&request_body)?);

    // 6. Send request and capture raw response
    let apply_url = format!("{}/api/contract-sub-provider/user/apikey/apply", base_url);
    println!("\n🌐 Sending request to: {}", apply_url);

    let response = client
        .post(&apply_url)
        .json(&request_body)
        .send()
        .await?;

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

    // 7. Save raw response to file
    let timestamp_str = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!(
        "crates/astros-apikey/tests/raw_responses/apply_{}.json",
        timestamp_str
    );

    let output = serde_json::json!({
        "endpoint": apply_url,
        "timestamp": timestamp_str.to_string(),
        "request": request_body,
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
