//! Example: Capture raw responses for private query endpoints
//!
//! Usage:
//!   cargo run -p astros-rest --example capture_private_queries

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

fn sanitize_path(path: &str) -> String {
    path.trim_start_matches('/')
        .replace('/', "_")
        .replace('?', "_")
        .replace('&', "_")
        .replace('=', "_")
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

async fn capture(
    client: &reqwest::Client,
    base_url: &str,
    path: &str,
    method: &str,
    params: BTreeMap<String, String>,
    api_key: &str,
    api_secret: &str,
    out_dir: &str,
) -> Result<()> {
    let (query_str, sig) = sign_query_params_with_string(&params, api_secret);
    let url = format!("{base_url}{path}?{query_str}");
    let headers = build_headers(api_key, &sig, "application/x-www-form-urlencoded")?;

    let resp = match method {
        "POST" => client
            .post(&url)
            .headers(headers)
            .body("")
            .send()
            .await
            .context("POST failed")?,
        "GET" => client
            .get(&url)
            .headers(headers)
            .send()
            .await
            .context("GET failed")?,
        _ => anyhow::bail!("unsupported method: {}", method),
    };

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
        request_params: params,
        response: CaptureResponse {
            status,
            headers: headers_vec,
            body,
        },
    };

    let safe_name = sanitize_path(path);
    let out_path = format!("{}/private_{}_{}.json", out_dir, safe_name, ts);
    fs::write(&out_path, serde_json::to_string_pretty(&record)?)
        .context("write capture file")?;

    println!("Saved {}", out_path);
    Ok(())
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
    let pair = std::env::var("ASTROS_PAIR").unwrap_or_else(|_| "BTC-USD".to_string());
    let contract_pair_id = std::env::var("ASTROS_CONTRACT_PAIR_ID")
        .unwrap_or_else(|_| "2".to_string());

    let out_dir = "tests/raw";
    fs::create_dir_all(out_dir).context("create tests/raw")?;

    let client = reqwest::Client::new();

    // Position list
    let mut params = BTreeMap::new();
    params.insert("pairName".into(), pair.clone());
    params.insert("pageNo".into(), "1".to_string());
    params.insert("pageSize".into(), "20".to_string());
    params.insert("timestamp".into(), astros_rest::AstrosRestClient::now_ms().to_string());
    capture(
        &client,
        &base_url,
        "/api/third/hot/order/selectContractPositionList",
        "POST",
        params,
        &api_key,
        &api_secret,
        out_dir,
    )
    .await?;

    // Match result list
    let mut params = BTreeMap::new();
    params.insert("pairName".into(), pair.clone());
    params.insert("pageNo".into(), "1".to_string());
    params.insert("pageSize".into(), "20".to_string());
    params.insert("timestamp".into(), astros_rest::AstrosRestClient::now_ms().to_string());
    capture(
        &client,
        &base_url,
        "/api/third/order/selectContractMatchPairList",
        "POST",
        params,
        &api_key,
        &api_secret,
        out_dir,
    )
    .await?;

    // User leverage
    let mut params = BTreeMap::new();
    params.insert("contractPairId".into(), contract_pair_id);
    params.insert("timestamp".into(), astros_rest::AstrosRestClient::now_ms().to_string());
    capture(
        &client,
        &base_url,
        "/api/third/v1/trade/getUserLever",
        "GET",
        params,
        &api_key,
        &api_secret,
        out_dir,
    )
    .await?;

    // Maker earnings info
    let mut params = BTreeMap::new();
    params.insert("timestamp".into(), astros_rest::AstrosRestClient::now_ms().to_string());
    params.insert("limit".into(), "50".to_string());
    capture(
        &client,
        &base_url,
        "/api/third/v1/rebates/maker/earnings",
        "GET",
        params,
        &api_key,
        &api_secret,
        out_dir,
    )
    .await?;

    // Maker earnings trade history
    let mut params = BTreeMap::new();
    params.insert("pairName".into(), pair);
    params.insert("timestamp".into(), astros_rest::AstrosRestClient::now_ms().to_string());
    params.insert("limit".into(), "50".to_string());
    capture(
        &client,
        &base_url,
        "/api/third/v1/rebates/maker/earnings/trade",
        "GET",
        params,
        &api_key,
        &api_secret,
        out_dir,
    )
    .await?;

    Ok(())
}
