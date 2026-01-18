//! Example: Capture API response with proper headers
//!
//! This version adds browser-like headers to bypass CloudFront/WAF blocking
//!
//! Usage:
//!   cargo run --example capture_apply_with_headers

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

    println!("🔍 Testing API with browser-like headers");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let sui = astros_sui::SuiEd25519::from_private_key_str(&private_key)?;
    println!("✅ Sui wallet: {}", sui.address);

    // Build client with browser-like headers
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .build()?;

    // Test 1: Server time with headers
    println!("\n📡 Test 1: Getting server time with headers");
    let time_url = format!("{}/api/third/info/time", base_url);

    let time_response = client
        .get(&time_url)
        .header("Accept", "application/json")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Origin", "https://astros.ag")
        .header("Referer", "https://astros.ag/")
        .send()
        .await?;

    let time_status = time_response.status();
    let time_body = time_response.text().await?;

    println!("   Status: {}", time_status);
    println!("   Body: {}", time_body);

    let timestamp: i64 = if time_status.is_success() {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&time_body) {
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
        }
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    };

    println!("   Using timestamp: {}", timestamp);

    // Test 2: API key apply with headers
    println!("\n📝 Test 2: Applying for API key with headers");
    let label = "test-with-headers";
    let message = astros_sui::msg_create_api_key(label, timestamp);
    let signature = sui.sign_personal_message_base64(&message)?;

    let request_body = serde_json::json!({
        "address": sui.address,
        "label": label,
        "timestamp": timestamp,
        "signature": signature,
    });

    println!("   Request: {}", serde_json::to_string_pretty(&request_body)?);

    let apply_url = format!("{}/api/contract-sub-provider/user/apikey/apply", base_url);

    let response = client
        .post(&apply_url)
        .header("Accept", "application/json")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Content-Type", "application/json")
        .header("Origin", "https://astros.ag")
        .header("Referer", "https://astros.ag/")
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

    // Save response
    let timestamp_str = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!(
        "crates/astros-apikey/tests/raw_responses/apply_with_headers_{}.json",
        timestamp_str
    );

    let output = serde_json::json!({
        "endpoint": apply_url,
        "timestamp": timestamp_str.to_string(),
        "headers_used": {
            "User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            "Accept": "application/json",
            "Accept-Language": "en-US,en;q=0.9",
            "Content-Type": "application/json",
            "Origin": "https://astros.ag",
            "Referer": "https://astros.ag/"
        },
        "request": request_body,
        "response": {
            "status": status.as_u16(),
            "body": body,
        }
    });

    fs::write(&filename, serde_json::to_string_pretty(&output)?)?;
    println!("\n💾 Response saved to: {}", filename);

    Ok(())
}
