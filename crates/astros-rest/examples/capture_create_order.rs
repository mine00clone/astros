//! Example: Capture raw response for order create (POST /api/third/hot/order/create)
//!
//! Usage:
//!   ASTROS_ENV=dev ASTROS_ORDER_PRICE=1.0971 ASTROS_ORDER_QTY=4.557469693 \\
//!   cargo run -p astros-rest --example capture_create_order

use anyhow::{Context, Result};
use astros_config::AstrosConfig;
use astros_signing::sign_query_params_with_string;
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
    let api_key = std::env::var("ASTROS_API_KEY")
        .context("ASTROS_API_KEY not set")?;
    let api_secret = std::env::var("ASTROS_API_SECRET")
        .context("ASTROS_API_SECRET not set")?;

    let pair = match std::env::var("ASTROS_PAIR") {
        Ok(pair) => pair,
        Err(_) => config
            .trading
            .pairs
            .first()
            .cloned()
            .context("ASTROS_PAIR not set and trading.pairs is empty")?,
    };
    let price = std::env::var("ASTROS_ORDER_PRICE").context("ASTROS_ORDER_PRICE not set")?;
    let quantity = std::env::var("ASTROS_ORDER_QTY").context("ASTROS_ORDER_QTY not set")?;
    let lever = std::env::var("ASTROS_ORDER_LEVER")
        .ok()
        .unwrap_or_else(|| config.trading.leverage.to_string());
    let position_type = std::env::var("ASTROS_POSITION_TYPE")
        .ok()
        .unwrap_or_else(|| config.trading.position_type.to_string());

    let ts = astros_rest::AstrosRestClient::now_ms().to_string();
    let client_order_id = ts.clone();

    let mut params = BTreeMap::new();
    params.insert("pairName".into(), pair);
    params.insert("clientOrderId".into(), client_order_id);
    params.insert("price".into(), price);
    params.insert("quantity".into(), quantity);
    params.insert("lever".into(), lever);
    params.insert("isLong".into(), "true".to_string());
    params.insert("isMarket".into(), "false".to_string());
    params.insert("positionType".into(), position_type);
    params.insert("matchType".into(), "4".to_string()); // POST_ONLY
    params.insert("timestamp".into(), ts);

    let (query_str, sig) = sign_query_params_with_string(&params, &api_secret);
    let url = format!("{}/api/third/hot/order/create?{}", base_url, query_str);
    let headers = build_headers(&api_key, &sig, "text/plain")?;

    let resp = reqwest::Client::new()
        .post(&url)
        .headers(headers)
        .body("")
        .send()
        .await
        .context("order create failed")?;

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
    let out_path = format!("{}/private_order_create_{}.json", out_dir, record.timestamp_ms);
    fs::write(&out_path, serde_json::to_string_pretty(&record)?)
        .context("write capture file")?;

    println!("Saved {}", out_path);
    Ok(())
}
