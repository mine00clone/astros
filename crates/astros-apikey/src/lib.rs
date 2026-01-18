//! Astros API Key management client
//!
//! Provides methods to apply/list/remove API keys using Sui wallet signatures.

use anyhow::{bail, Context, Result};
use astros_types::AstrosErrorCode;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Clone)]
pub struct ApiKeyClient {
    base_url: String,
    http: Client,
}

impl ApiKeyClient {
    pub fn new(base_url: &str) -> Self {
        // Build client with browser-like headers to bypass CloudFront/WAF blocking
        let client = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .build()
            .expect("Failed to build HTTP client");

        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: client,
        }
    }

    /// Add browser-like headers to request
    fn add_common_headers(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        builder
            .header("Accept", "application/json")
            .header("Accept-Language", "en-US,en;q=0.9")
            .header("Origin", "https://astros.ag")
            .header("Referer", "https://astros.ag/")
    }

    /// Get server time in milliseconds (prevents timestamp drift)
    pub async fn server_time_ms(&self) -> Result<i64> {
        #[derive(Deserialize)]
        #[allow(dead_code)]
        struct Envelope {
            error: bool,
            code: AstrosErrorCode,
            msg: String,
            data: i64,
            sid: Option<String>,
            timestamp: Option<i64>,
        }

        let url = format!("{}/api/third/info/time", self.base_url);
        let response = self.add_common_headers(self.http.get(&url))
            .send()
            .await
            .context("Failed to fetch server time")?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            bail!("HTTP {} error fetching server time: {}", status, body);
        }

        let env: Envelope = serde_json::from_str(&body)
            .with_context(|| format!("Failed to parse server time response: {}", body))?;

        if env.code.is_error() {
            bail!(
                "Server time failed: {} - {}",
                env.code,
                env.code.description()
            );
        }
        Ok(env.data)
    }

    /// POST /api/contract-sub-provider/user/apikey/apply
    pub async fn apply(&self, req: ApplyRequest) -> Result<ApplyData> {
        #[derive(Deserialize)]
        #[allow(dead_code)]
        struct Envelope {
            error: bool,
            code: AstrosErrorCode,
            msg: String,
            data: Option<ApplyData>,
            sid: Option<String>,
            timestamp: Option<i64>,
        }

        let url = format!(
            "{}/api/contract-sub-provider/user/apikey/apply",
            self.base_url
        );

        let response = self.add_common_headers(self.http.post(&url))
            .json(&req)
            .send()
            .await
            .context("API key apply request failed")?;

        let status = response.status();
        let response_text = response.text().await
            .context("Failed to read response body")?;

        if !status.is_success() {
            bail!("HTTP {} error: {}", status, response_text);
        }

        if response_text.is_empty() {
            bail!("API returned empty response (HTTP {})", status);
        }

        let env: Envelope = serde_json::from_str(&response_text)
            .with_context(|| format!(
                "Failed to parse response as JSON (HTTP {}). Response body: {}",
                status,
                response_text
            ))?;

        if env.code.is_error() {
            bail!(
                "API key apply failed: {} - {}. Message: {}",
                env.code,
                env.code.description(),
                env.msg
            );
        }

        env.data.ok_or_else(|| anyhow::anyhow!("API response missing data field"))
    }

    /// POST /api/contract-sub-provider/user/apikey/list
    pub async fn list(&self, req: ListRequest) -> Result<serde_json::Value> {
        let url = format!(
            "{}/api/contract-sub-provider/user/apikey/list",
            self.base_url
        );

        let response = self.add_common_headers(self.http.post(&url))
            .json(&req)
            .send()
            .await
            .context("API key list request failed")?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            bail!("HTTP {} error: {}", status, body);
        }

        let val: serde_json::Value = serde_json::from_str(&body)
            .with_context(|| format!("Failed to parse list response: {}", body))?;

        Ok(val)
    }

    /// POST /api/contract-sub-provider/user/apikey/remove
    pub async fn remove(&self, req: RemoveRequest) -> Result<bool> {
        #[derive(Deserialize)]
        #[allow(dead_code)]
        struct Envelope {
            error: bool,
            code: AstrosErrorCode,
            msg: String,
            data: bool,
            sid: Option<String>,
            timestamp: Option<i64>,
        }

        let url = format!(
            "{}/api/contract-sub-provider/user/apikey/remove",
            self.base_url
        );

        let response = self.add_common_headers(self.http.post(&url))
            .json(&req)
            .send()
            .await
            .context("API key remove request failed")?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            bail!("HTTP {} error: {}", status, body);
        }

        let env: Envelope = serde_json::from_str(&body)
            .with_context(|| format!("Failed to parse remove response: {}", body))?;

        if env.code.is_error() {
            bail!(
                "API key remove failed: {} - {}. Message: {}",
                env.code,
                env.code.description(),
                env.msg
            );
        }
        Ok(env.data)
    }
}

#[derive(Debug, Serialize)]
pub struct ApplyRequest {
    pub address: String,
    pub label: String,
    #[serde(rename = "ipWhitelist", skip_serializing_if = "Option::is_none")]
    pub ip_whitelist: Option<String>,
    pub timestamp: i64,
    pub signature: String,
}

#[derive(Debug, Deserialize)]
pub struct ApplyData {
    #[serde(rename = "apiKey")]
    pub api_key: String,
    #[serde(rename = "apiSecret")]
    pub api_secret: String,
    pub label: String,
    #[serde(rename = "signType")]
    pub sign_type: i32,
    pub status: i32,
    #[serde(rename = "createTime")]
    pub create_time: String,
}

#[derive(Debug, Serialize)]
pub struct ListRequest {
    pub address: String,
    pub timestamp: i64,
    pub signature: String,
}

#[derive(Debug, Serialize)]
pub struct RemoveRequest {
    pub address: String,
    #[serde(rename = "apiKey")]
    pub api_key: String,
    pub timestamp: i64,
    pub signature: String,
}
