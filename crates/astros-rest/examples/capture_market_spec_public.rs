//! Example: Capture raw response for public market-spec-like endpoints
//!
//! Usage:
//!   cargo run -p astros-rest --example capture_market_spec_public

use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::Serialize;
use std::fs;

#[derive(Serialize)]
struct CaptureResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

#[derive(Serialize)]
struct CaptureRecord {
    endpoint: String,
    timestamp_ms: i64,
    response: CaptureResponse,
}

fn sanitize_path(path: &str) -> String {
    path.trim_start_matches('/')
        .replace('/', "_")
        .replace('?', "_")
        .replace('&', "_")
        .replace('=', "_")
}

fn build_headers() -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(
        "User-Agent",
        HeaderValue::from_static(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        ),
    );
    h.insert("Accept", HeaderValue::from_static("application/json"));
    h.insert("Accept-Language", HeaderValue::from_static("en-US,en;q=0.9"));
    h.insert("Origin", HeaderValue::from_static("https://astros.ag"));
    h.insert("Referer", HeaderValue::from_static("https://astros.ag/"));
    h
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());
    let path = std::env::var("ASTROS_MARKET_SPEC_PUBLIC_PATH")
        .unwrap_or_else(|_| "/api/third/info/pairs".to_string());
    let pair = std::env::var("ASTROS_PAIR").ok();

    let out_dir = "tests/raw";
    fs::create_dir_all(out_dir).context("create tests/raw")?;

    let client = reqwest::Client::new();

    let mut url = format!("{base_url}{path}");
    if let Some(pair) = pair {
        let sep = if url.contains('?') { '&' } else { '?' };
        url = format!("{url}{sep}pairName={pair}");
    }

    let resp = client
        .get(&url)
        .headers(build_headers())
        .send()
        .await
        .context("GET failed")?;

    let status = resp.status().as_u16();
    let headers_vec = resp
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or_default().to_string()))
        .collect::<Vec<_>>();
    let body = resp.text().await.unwrap_or_default();

    let ts = astros_rest::AstrosRestClient::now_ms();
    let record = CaptureRecord {
        endpoint: url,
        timestamp_ms: ts,
        response: CaptureResponse {
            status,
            headers: headers_vec,
            body,
        },
    };

    let safe_name = sanitize_path(&path);
    let out_path = format!("{}/public_{}_{}.json", out_dir, safe_name, ts);
    fs::write(&out_path, serde_json::to_string_pretty(&record)?)
        .context("write capture file")?;

    println!("Saved {}", out_path);
    Ok(())
}
