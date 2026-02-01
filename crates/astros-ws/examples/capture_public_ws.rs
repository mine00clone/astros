//! Example: Capture raw public WebSocket messages (kline/depth/trade)
//!
//! Usage:
//!   cargo run -p astros-ws --example capture_public_ws

use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::time::Duration;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

#[derive(Serialize)]
struct WsCapture {
    ws_url: String,
    pair: String,
    period: String,
    timestamp_ms: i64,
    sent: Vec<serde_json::Value>,
    received: Vec<String>,
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn sanitize(name: &str) -> String {
    name.replace('/', "_").replace('?', "_").replace('&', "_").replace('=', "_")
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let ws_url = std::env::var("ASTROS_WS_URL")
        .unwrap_or_else(|_| "wss://api.astros.ag/api/market/ws".to_string());
    let pair = std::env::var("ASTROS_PAIR").unwrap_or_else(|_| "BTC-USD".to_string());
    let period = std::env::var("ASTROS_KLINE_PERIOD").unwrap_or_else(|_| "1HOUR".to_string());
    let out_dir = "tests/raw";
    fs::create_dir_all(out_dir).context("create tests/raw")?;

    let mut request = ws_url
        .as_str()
        .into_client_request()
        .context("build ws request")?;
    request.headers_mut().insert(
        "User-Agent",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
            .parse()
            .unwrap(),
    );
    request.headers_mut().insert("Origin", "https://astros.ag".parse().unwrap());
    request
        .headers_mut()
        .insert("Accept-Language", "en-US,en;q=0.9".parse().unwrap());
    request.headers_mut().insert("Cache-Control", "no-cache".parse().unwrap());
    request.headers_mut().insert("Pragma", "no-cache".parse().unwrap());

    let (ws_stream, _) = tokio_tungstenite::connect_async(request)
        .await
        .context("connect ws")?;
    let (mut write, mut read) = ws_stream.split();

    let mut sent = Vec::new();

    let ts = now_ms();
    let kline_msg = json!({
        "event": "api_kline",
        "method": "SUBSCRIBE",
        "pair": pair,
        "period": period,
        "timestamp": ts
    });
    sent.push(kline_msg.clone());
    write.send(Message::Text(kline_msg.to_string())).await?;

    let depth_msg = json!({
        "event": "api_depth",
        "method": "SUBSCRIBE",
        "pair": pair,
        "timestamp": ts
    });
    sent.push(depth_msg.clone());
    write.send(Message::Text(depth_msg.to_string())).await?;

    let trade_msg = json!({
        "event": "api_trade",
        "method": "SUBSCRIBE",
        "pair": pair,
        "period": period,
        "timestamp": ts
    });
    sent.push(trade_msg.clone());
    write.send(Message::Text(trade_msg.to_string())).await?;

    let mut received = Vec::new();
    let deadline = Duration::from_secs(10);
    let start = now_ms();

    while now_ms() - start < deadline.as_millis() as i64 {
        if let Ok(Some(msg)) = timeout(Duration::from_millis(500), read.next()).await {
            if let Ok(msg) = msg {
                match msg {
                    Message::Text(text) => received.push(text),
                    Message::Binary(bin) => received.push(format!("(binary) {} bytes", bin.len())),
                    _ => {}
                }
            }
        }
    }

    let ts = now_ms();
    let record = WsCapture {
        ws_url: ws_url.clone(),
        pair: pair.clone(),
        period: period.clone(),
        timestamp_ms: ts,
        sent,
        received,
    };

    let file_name = format!(
        "{}/ws_public_{}_{}_{}.json",
        out_dir,
        sanitize(&pair),
        sanitize(&period),
        ts
    );
    fs::write(&file_name, serde_json::to_string_pretty(&record)?)
        .context("write ws capture")?;

    println!("Saved {}", file_name);
    Ok(())
}
