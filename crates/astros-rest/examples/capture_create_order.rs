//! Example: Capture raw response for order create (POST /api/third/hot/order/create)
//!
//! Usage:
//!   ASTROS_PAIR=BTC-USD ASTROS_ORDER_PRICE=1.0971 ASTROS_ORDER_QTY=4.557469693 \\
//!   ASTROS_ORDER_LEVER=1 ASTROS_POSITION_TYPE=4 ASTROS_ORDER_IS_LONG=true \\
//!   ASTROS_ORDER_IS_MARKET=false ASTROS_ORDER_MATCH_TYPE=1 \\
//!   cargo run -p astros-rest --example capture_create_order

use anyhow::{Context, Result};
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

    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());
    let api_key = std::env::var("ASTROS_API_KEY")
        .context("ASTROS_API_KEY not set")?;
    let api_secret = std::env::var("ASTROS_API_SECRET")
        .context("ASTROS_API_SECRET not set")?;

    let pair = std::env::var("ASTROS_PAIR").context("ASTROS_PAIR not set")?;
    let price = std::env::var("ASTROS_ORDER_PRICE").context("ASTROS_ORDER_PRICE not set")?;
    let quantity = std::env::var("ASTROS_ORDER_QTY").context("ASTROS_ORDER_QTY not set")?;
    let lever = std::env::var("ASTROS_ORDER_LEVER").context("ASTROS_ORDER_LEVER not set")?;
    let position_type = std::env::var("ASTROS_POSITION_TYPE")
        .context("ASTROS_POSITION_TYPE not set")?;
    let is_long = std::env::var("ASTROS_ORDER_IS_LONG")
        .context("ASTROS_ORDER_IS_LONG not set")?;
    let is_market = std::env::var("ASTROS_ORDER_IS_MARKET")
        .context("ASTROS_ORDER_IS_MARKET not set")?;
    let match_type = std::env::var("ASTROS_ORDER_MATCH_TYPE")
        .context("ASTROS_ORDER_MATCH_TYPE not set")?;

    let ts = astros_rest::AstrosRestClient::now_ms().to_string();
    let client_order_id = ts.clone();

    let mut params = BTreeMap::new();
    params.insert("pairName".into(), pair);
    params.insert("clientOrderId".into(), client_order_id);
    params.insert("price".into(), price);
    params.insert("quantity".into(), quantity);
    params.insert("lever".into(), lever);
    params.insert("isLong".into(), is_long);
    params.insert("isMarket".into(), is_market);
    params.insert("positionType".into(), position_type);
    params.insert("matchType".into(), match_type);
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
