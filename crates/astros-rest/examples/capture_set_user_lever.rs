//! Example: Capture raw response for setUserLever (POST /api/third/v1/trade/setUserLever)
//!
//! Usage:
//!   ASTROS_ENV=dev ASTROS_CONTRACT_PAIR_ID=18 \\
//!   cargo run -p astros-rest --example capture_set_user_lever

use anyhow::{Context, Result};
use astros_config::AstrosConfig;
use astros_signing::build_canonical_json;
use astros_signing::sign_json;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::Serialize;
use std::collections::BTreeMap;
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
    request_params: BTreeMap<String, String>,
    response: CaptureResponse,
}

fn build_headers(api_key: &str, signature: &str, content_type: &str) -> Result<HeaderMap> {
    let mut h = HeaderMap::new();
    h.insert(
        "APIKEY",
        HeaderValue::from_str(api_key).context("invalid APIKEY")?,
    );
    h.insert(
        "signature",
        HeaderValue::from_str(signature).context("invalid signature")?,
    );
    h.insert(
        CONTENT_TYPE,
        HeaderValue::from_str(content_type).context("invalid content-type")?,
    );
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
    Ok(h)
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let env = std::env::var("ASTROS_ENV").unwrap_or_else(|_| "dev".to_string());
    let config = AstrosConfig::load(&env).context("load config")?;
    let base_url = config.network.rest_base_url.clone();
    let api_key = std::env::var("ASTROS_API_KEY").context("ASTROS_API_KEY not set")?;
    let api_secret =
        std::env::var("ASTROS_API_SECRET").context("ASTROS_API_SECRET not set")?;

    let contract_pair_id =
        std::env::var("ASTROS_CONTRACT_PAIR_ID").context("ASTROS_CONTRACT_PAIR_ID not set")?;
    let lever = std::env::var("ASTROS_LEVER")
        .ok()
        .unwrap_or_else(|| config.trading.leverage.to_string());
    let position_type = std::env::var("ASTROS_POSITION_TYPE")
        .ok()
        .unwrap_or_else(|| config.trading.position_type.to_string());

    let mut params = BTreeMap::new();
    params.insert("contractPairId".into(), contract_pair_id);
    params.insert("positionType".into(), position_type);
    params.insert("lever".into(), lever);

    let ts = astros_rest::AstrosRestClient::now_ms().to_string();
    params.insert("timestamp".into(), ts.clone());

    let body_json = build_canonical_json(&params)?;
    let sig = sign_json(&body_json, &api_secret);
    let url = format!("{}/api/third/v1/trade/setUserLever", base_url);
    let headers = build_headers(&api_key, &sig, "application/json")?;

    let resp = reqwest::Client::new()
        .post(&url)
        .headers(headers)
        .body(body_json)
        .send()
        .await
        .context("setUserLever failed")?;

    let status = resp.status().as_u16();
    let headers_vec = resp
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or_default().to_string()))
        .collect::<Vec<_>>();
    let body = resp.text().await.unwrap_or_default();

    let record = CaptureRecord {
        endpoint: url,
        timestamp_ms: astros_rest::AstrosRestClient::now_ms(),
        request_params: params,
        response: CaptureResponse {
            status,
            headers: headers_vec,
            body,
        },
    };

    let out_dir = "tests/raw";
    fs::create_dir_all(out_dir).context("create tests/raw")?;
    let out_path = format!("{}/private_set_user_lever_{}.json", out_dir, record.timestamp_ms);
    fs::write(&out_path, serde_json::to_string_pretty(&record)?)
        .context("write capture file")?;

    println!("Saved {}", out_path);
    Ok(())
}
