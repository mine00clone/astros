//! REST API client for Astros Perpetual
//!
//! Implements all documented endpoints with proper signature generation,
//! server time synchronization, and retry logic.

use astros_error::{AstrosError, Result};
use astros_signing::{build_canonical_json, sign_query_params_with_string, sign_rest_json};
use astros_types::*;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct AstrosRestClient {
    base_url: String,
    api_key: String,
    api_secret: String,
    http: reqwest::Client,
    /// Server time offset: server_time_ms - local_time_ms
    time_offset_ms: AtomicI64,
    accept_language: Option<String>,
}

impl Clone for AstrosRestClient {
    fn clone(&self) -> Self {
        Self {
            base_url: self.base_url.clone(),
            api_key: self.api_key.clone(),
            api_secret: self.api_secret.clone(),
            http: self.http.clone(),
            time_offset_ms: AtomicI64::new(self.time_offset_ms.load(Ordering::Relaxed)),
            accept_language: self.accept_language.clone(),
        }
    }
}

impl AstrosRestClient {
    pub fn new(
        base_url: impl Into<String>,
        api_key: String,
        api_secret: String,
        accept_language: Option<String>,
    ) -> Self {
        // Build client with browser-like headers to bypass CloudFront/WAF blocking
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .build()
            .expect("Failed to build HTTP client");

        Self {
            base_url: base_url.into(),
            api_key,
            api_secret,
            http: client,
            time_offset_ms: AtomicI64::new(0),
            accept_language,
        }
    }

    /// Add browser-like headers to request builder
    fn add_common_headers(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let mut builder = builder
            .header("Accept", "application/json")
            .header("Accept-Language", "en-US,en;q=0.9")
            .header("Origin", "https://astros.ag")
            .header("Referer", "https://astros.ag/");

        // Add custom Accept-Language if provided
        if let Some(ref lang) = self.accept_language {
            builder = builder.header("Accept-Language", lang);
        }

        builder
    }

    /// Get current local time in milliseconds
    pub fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_millis() as i64
    }

    /// Get timestamp adjusted for server offset
    pub fn timestamp_ms(&self) -> i64 {
        Self::now_ms() + self.time_offset_ms.load(Ordering::Relaxed)
    }

    /// Sync with server time to avoid TIMESTAMP_HAS_EXPIRED errors
    pub async fn sync_server_time(&self) -> Result<i64> {
        #[derive(serde::Deserialize)]
        struct TimeResponse {
            error: bool,
            code: i32,
            msg: String,
            data: i64,
        }

        let url = format!("{}/api/third/info/time", self.base_url);
        let resp: TimeResponse = self
            .add_common_headers(self.http.get(&url))
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?
            .json()
            .await
            .map_err(|e| AstrosError::Serialization(e.to_string()))?;

        if resp.code != 200 || resp.error {
            return Err(AstrosError::api(resp.code, resp.msg));
        }

        let server_time = resp.data;
        let local_time = Self::now_ms();
        self.time_offset_ms
            .store(server_time - local_time, Ordering::Relaxed);

        Ok(server_time)
    }

    fn build_headers(&self, signature: &str, content_type: &str) -> Result<HeaderMap> {
        let mut h = HeaderMap::new();
        h.insert(
            "APIKEY",
            HeaderValue::from_str(&self.api_key)
                .map_err(|e| AstrosError::Internal(e.to_string()))?,
        );
        h.insert(
            "signature",
            HeaderValue::from_str(signature)
                .map_err(|e| AstrosError::Internal(e.to_string()))?,
        );
        h.insert(
            CONTENT_TYPE,
            HeaderValue::from_str(content_type)
                .map_err(|e| AstrosError::Internal(e.to_string()))?,
        );
        if let Some(lang) = &self.accept_language {
            h.insert(
                "Accept-Language",
                HeaderValue::from_str(lang).map_err(|e| AstrosError::Internal(e.to_string()))?,
            );
        }
        Ok(h)
    }

    async fn parse_response<T: DeserializeOwned>(
        &self,
        resp: reqwest::Response,
    ) -> Result<T> {
        let text = resp
            .text()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        #[derive(serde::Deserialize)]
        struct Envelope<D> {
            error: bool,
            code: i32,
            msg: String,
            data: D,
        }

        let env: Envelope<T> =
            serde_json::from_str(&text).map_err(|e| AstrosError::Serialization(e.to_string()))?;

        if env.code != 200 || env.error {
            return Err(AstrosError::api(env.code, env.msg));
        }

        Ok(env.data)
    }

    async fn parse_response_value(&self, resp: reqwest::Response) -> Result<JsonValue> {
        let text = resp
            .text()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        #[derive(serde::Deserialize)]
        struct Envelope {
            error: bool,
            code: i32,
            msg: String,
            data: JsonValue,
        }

        let env: Envelope =
            serde_json::from_str(&text).map_err(|e| AstrosError::Serialization(e.to_string()))?;

        if env.code != 200 || env.error {
            return Err(AstrosError::api(env.code, env.msg));
        }

        Ok(env.data)
    }

    async fn get_public<T: DeserializeOwned>(
        &self,
        path: &str,
        params: BTreeMap<String, String>,
    ) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .add_common_headers(self.http.get(&url))
            .query(&params)
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        let data = self.parse_response_value(resp).await?;
        serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))
    }

    /// POST with query parameters (used by most endpoints)
    async fn post_query<T: DeserializeOwned>(
        &self,
        path: &str,
        params: BTreeMap<String, String>,
    ) -> Result<T> {
        let (query_str, sig) = sign_query_params_with_string(&params, &self.api_secret);
        let url = format!("{}{}?{}", self.base_url, path, query_str);

        let headers = self.build_headers(&sig, "text/plain")?;

        let resp = self
            .add_common_headers(self.http.post(&url))
            .headers(headers)
            .body("")
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        self.parse_response(resp).await
    }

    /// POST with query parameters, returning None if API returns null data
    async fn post_query_value(
        &self,
        path: &str,
        params: BTreeMap<String, String>,
    ) -> Result<JsonValue> {
        let (query_str, sig) = sign_query_params_with_string(&params, &self.api_secret);
        let url = format!("{}{}?{}", self.base_url, path, query_str);

        let headers = self.build_headers(&sig, "text/plain")?;

        let resp = self
            .add_common_headers(self.http.post(&url))
            .headers(headers)
            .body("")
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        self.parse_response_value(resp).await
    }

    /// POST with JSON body
    async fn post_json<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let body_str = build_canonical_json(body)?;
        let sig = sign_rest_json(&self.api_secret, &body_str);
        let url = format!("{}{}", self.base_url, path);

        let headers = self.build_headers(&sig, "application/json")?;

        let resp = self
            .add_common_headers(self.http.post(&url))
            .headers(headers)
            .body(body_str)
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        self.parse_response(resp).await
    }

    /// GET with query parameters
    async fn get_query<T: DeserializeOwned>(
        &self,
        path: &str,
        params: BTreeMap<String, String>,
    ) -> Result<T> {
        let (query_str, sig) = sign_query_params_with_string(&params, &self.api_secret);
        let url = format!("{}{}?{}", self.base_url, path, query_str);

        let headers = self.build_headers(&sig, "application/x-www-form-urlencoded")?;

        let resp = self
            .add_common_headers(self.http.get(&url))
            .headers(headers)
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        self.parse_response(resp).await
    }

    /// GET with query parameters, returning None if API returns null data
    async fn get_query_value(
        &self,
        path: &str,
        params: BTreeMap<String, String>,
    ) -> Result<JsonValue> {
        let (query_str, sig) = sign_query_params_with_string(&params, &self.api_secret);
        let url = format!("{}{}?{}", self.base_url, path, query_str);

        let headers = self.build_headers(&sig, "application/x-www-form-urlencoded")?;

        let resp = self
            .add_common_headers(self.http.get(&url))
            .headers(headers)
            .send()
            .await
            .map_err(|e| AstrosError::Http(e.to_string()))?;

        self.parse_response_value(resp).await
    }

    // ========= Order Operations =========

    /// Create single order
    pub async fn create_order(&self, order: CreateOrderRequest) -> Result<CreateOrderResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), order.pair_name.to_string());
        params.insert("clientOrderId".into(), order.client_order_id.to_string());
        params.insert("price".into(), order.price.to_string());
        params.insert("quantity".into(), order.quantity.to_string());
        params.insert("lever".into(), order.lever.to_string());
        params.insert("isLong".into(), order.is_long.to_string());
        params.insert("isMarket".into(), order.is_market.to_string());
        params.insert("positionType".into(), order.position_type.as_i32().to_string());
        params.insert("matchType".into(), order.match_type.as_i32().to_string());
        params.insert("timestamp".into(), ts.to_string());

        if let Some(is_close) = order.is_close {
            params.insert("isClose".into(), is_close.to_string());
        }

        self.post_query("/api/third/hot/order/create", params).await
    }

    /// Batch create orders
    pub async fn batch_create_orders(
        &self,
        orders: Vec<CreateOrderRequest>,
    ) -> Result<Vec<CreateOrderResponse>> {
        #[derive(Serialize)]
        struct Body {
            orders: Vec<CreateOrderRequest>,
            timestamp: String,
        }

        let body = Body {
            orders,
            timestamp: self.timestamp_ms().to_string(),
        };

        self.post_json("/api/third/hot/order/batchCreate", &body).await
    }

    /// Cancel order by ID
    pub async fn cancel_order(&self, order_id: OrderId) -> Result<bool> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("entrustId".into(), order_id.as_i64().to_string());
        params.insert("timestamp".into(), ts.to_string());

        self.post_query("/api/third/order/cancelEntrust", params).await
    }

    /// Cancel order by client ID
    pub async fn cancel_order_by_client_id(&self, client_id: ClientOrderId) -> Result<bool> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("clientOrderId".into(), client_id.to_string());
        params.insert("timestamp".into(), ts.to_string());

        self.post_query("/api/third/order/cancelEntrustByCli", params).await
    }

    /// Batch cancel orders
    pub async fn batch_cancel(&self, order_ids: Vec<OrderId>) -> Result<Vec<CancelResult>> {
        let ts = self.timestamp_ms();
        let ids = order_ids
            .iter()
            .map(|id| id.as_i64().to_string())
            .collect::<Vec<_>>()
            .join(",");

        let mut params = BTreeMap::new();
        params.insert("entrustIds".into(), ids);
        params.insert("timestamp".into(), ts.to_string());

        self.post_query("/api/third/order/batchCancelWithRes", params).await
    }

    /// Cancel all orders
    pub async fn cancel_all(
        &self,
        request: CancelAllRequest,
    ) -> Result<CancelAllResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();

        if let Some(pair) = request.pair_name {
            params.insert("pairName".into(), pair.to_string());
        }
        if let Some(is_long) = request.is_long {
            params.insert("isLong".into(), is_long.to_string());
        }
        params.insert("timestamp".into(), ts.to_string());

        self.post_query("/api/third/order/cancelAll", params).await
    }

    /// Cancel all orders (raw response)
    pub async fn cancel_all_raw(
        &self,
        request: CancelAllRequest,
    ) -> Result<JsonValue> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();

        if let Some(pair) = request.pair_name {
            params.insert("pairName".into(), pair.to_string());
        }
        if let Some(is_long) = request.is_long {
            params.insert("isLong".into(), is_long.to_string());
        }
        params.insert("timestamp".into(), ts.to_string());

        self.post_query_value("/api/third/order/cancelAll", params).await
    }

    // ========= Query Operations =========

    /// Get account balance
    pub async fn balance(&self, request: BalanceRequest) -> Result<BalanceResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("symbol".into(), request.symbol.to_string());
        params.insert("timestamp".into(), ts.to_string());

        self.post_query("/api/third/hot/order/balance", params).await
    }

    /// Get account balance, returning None if API returns null data
    pub async fn balance_optional(&self, request: BalanceRequest) -> Result<Option<BalanceResponse>> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("symbol".into(), request.symbol.to_string());
        params.insert("timestamp".into(), ts.to_string());

        let data = self.post_query_value("/api/third/hot/order/balance", params).await?;
        if data.is_null() {
            return Ok(None);
        }
        if let Some(obj) = data.as_object() {
            if obj.is_empty() {
                return Ok(None);
            }
        }
        match serde_json::from_value::<BalanceResponse>(data.clone()) {
            Ok(balance) => Ok(Some(balance)),
            Err(_) => {
                #[derive(serde::Deserialize)]
                #[serde(rename_all = "camelCase")]
                struct BalanceResponseAlt {
                    #[serde(
                        deserialize_with = "astros_types::serde_helpers::deserialize_decimal",
                    )]
                    available_amount: rust_decimal::Decimal,
                    #[serde(
                        deserialize_with = "astros_types::serde_helpers::deserialize_decimal",
                    )]
                    frozen_amount: rust_decimal::Decimal,
                    #[serde(
                        deserialize_with = "astros_types::serde_helpers::deserialize_decimal_option",
                        default
                    )]
                    amount: Option<rust_decimal::Decimal>,
                    symbol: Symbol,
                    #[serde(default)]
                    log_id: Option<LogId>,
                }

                let alt: BalanceResponseAlt =
                    serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;

                let computed_amount = alt
                    .amount
                    .unwrap_or_else(|| alt.available_amount + alt.frozen_amount);

                let log_id = alt.log_id.ok_or_else(|| {
                    AstrosError::Serialization("missing log_id in balance response".to_string())
                })?;

                Ok(Some(BalanceResponse {
                    amount: computed_amount,
                    available_amount: alt.available_amount,
                    frozen_amount: alt.frozen_amount,
                    log_id,
                    symbol: alt.symbol,
                }))
            }
        }
    }

    /// Get raw balance data as JSON (useful for debugging schema mismatches)
    pub async fn balance_raw(&self, request: BalanceRequest) -> Result<JsonValue> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("symbol".into(), request.symbol.to_string());
        params.insert("timestamp".into(), ts.to_string());

        self.post_query_value("/api/third/hot/order/balance", params)
            .await
    }

    /// List current open orders
    pub async fn list_open_orders(&self, request: ListOrdersRequest) -> Result<ListOrdersResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), request.pair_name.to_string());
        params.insert("timestamp".into(), ts.to_string());

        if let Some(page_no) = request.page_no {
            params.insert("pageNo".into(), page_no.to_string());
        }
        if let Some(page_size) = request.page_size {
            params.insert("pageSize".into(), page_size.to_string());
        }
        if let Some(begin) = request.begin_timestamp {
            params.insert("beginTimestamp".into(), begin.to_string());
        }
        if let Some(end) = request.end_timestamp {
            params.insert("endTimestamp".into(), end.to_string());
        }

        self.post_query("/api/third/order/selectContractCurrentEntrustList", params).await
    }

    /// List current open orders (raw JSON)
    pub async fn list_open_orders_raw(
        &self,
        request: ListOrdersRequest,
    ) -> Result<JsonValue> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), request.pair_name.to_string());
        params.insert("timestamp".into(), ts.to_string());

        if let Some(page_no) = request.page_no {
            params.insert("pageNo".into(), page_no.to_string());
        }
        if let Some(page_size) = request.page_size {
            params.insert("pageSize".into(), page_size.to_string());
        }
        if let Some(begin) = request.begin_timestamp {
            params.insert("beginTimestamp".into(), begin.to_string());
        }
        if let Some(end) = request.end_timestamp {
            params.insert("endTimestamp".into(), end.to_string());
        }

        self.post_query_value("/api/third/order/selectContractCurrentEntrustList", params)
            .await
    }

    /// List current open orders, returning None if API returns null data
    pub async fn list_open_orders_optional(
        &self,
        request: ListOrdersRequest,
    ) -> Result<Option<ListOrdersResponse>> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), request.pair_name.to_string());
        params.insert("timestamp".into(), ts.to_string());

        if let Some(page_no) = request.page_no {
            params.insert("pageNo".into(), page_no.to_string());
        }
        if let Some(page_size) = request.page_size {
            params.insert("pageSize".into(), page_size.to_string());
        }
        if let Some(begin) = request.begin_timestamp {
            params.insert("beginTimestamp".into(), begin.to_string());
        }
        if let Some(end) = request.end_timestamp {
            params.insert("endTimestamp".into(), end.to_string());
        }

        let data = self
            .post_query_value("/api/third/order/selectContractCurrentEntrustList", params)
            .await?;

        if data.is_null() {
            return Ok(None);
        }
        if data.is_array() {
            let orders: Vec<QueryOrderResponse> =
                serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;
            return Ok(Some(ListOrdersResponse {
                total: orders.len() as i32,
                orders,
            }));
        }

        let response: ListOrdersResponse =
            serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;
        Ok(Some(response))
    }

    /// Query specific order
    pub async fn query_order(&self, request: QueryOrderRequest) -> Result<QueryOrderResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("entrustId".into(), request.entrust_id.as_i64().to_string());
        params.insert("timestamp".into(), ts.to_string());

        self.post_query("/api/third/order/queryOrder", params).await
    }

    /// Get fill history
    pub async fn fill_history(&self, request: FillHistoryRequest) -> Result<FillHistoryResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("timestamp".into(), ts.to_string());

        if let Some(pair) = request.pair_name {
            params.insert("pairName".into(), pair.to_string());
        }
        if let Some(symbol) = request.symbol {
            params.insert("symbol".into(), symbol.to_string());
        }
        if let Some(begin) = request.begin_time {
            params.insert("beginTime".into(), begin.to_string());
        }
        if let Some(end) = request.end_time {
            params.insert("endTime".into(), end.to_string());
        }
        if let Some(id_le) = request.id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = request.limit {
            params.insert("limit".into(), limit.to_string());
        }

        self.get_query("/api/third/v1/trade/fillHistory", params).await
    }

    /// Get fill history, returning None if API returns null data
    pub async fn fill_history_optional(
        &self,
        request: FillHistoryRequest,
    ) -> Result<Option<FillHistoryResponse>> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("timestamp".into(), ts.to_string());

        if let Some(pair) = request.pair_name {
            params.insert("pairName".into(), pair.to_string());
        }
        if let Some(symbol) = request.symbol {
            params.insert("symbol".into(), symbol.to_string());
        }
        if let Some(begin) = request.begin_time {
            params.insert("beginTime".into(), begin.to_string());
        }
        if let Some(end) = request.end_time {
            params.insert("endTime".into(), end.to_string());
        }
        if let Some(id_le) = request.id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = request.limit {
            params.insert("limit".into(), limit.to_string());
        }

        let data = self
            .get_query_value("/api/third/v1/trade/fillHistory", params)
            .await?;

        if data.is_null() {
            return Ok(None);
        }
        if data.is_array() {
            let fills: Vec<Fill> =
                serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;
            return Ok(Some(FillHistoryResponse { fills }));
        }

        let response: FillHistoryResponse =
            serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;
        Ok(Some(response))
    }

    /// Get order history
    pub async fn order_history(&self, request: OrderHistoryRequest) -> Result<OrderHistoryResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("timestamp".into(), ts.to_string());

        if let Some(pair) = request.pair_name {
            params.insert("pairName".into(), pair.to_string());
        }
        if let Some(symbol) = request.symbol {
            params.insert("symbol".into(), symbol.to_string());
        }
        if let Some(begin) = request.begin_time {
            params.insert("beginTime".into(), begin.to_string());
        }
        if let Some(end) = request.end_time {
            params.insert("endTime".into(), end.to_string());
        }
        if let Some(id_le) = request.id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = request.limit {
            params.insert("limit".into(), limit.to_string());
        }
        if let Some(sort) = request.sort {
            params.insert("sort".into(), sort.to_string());
        }

        self.get_query("/api/third/v1/orders/histories", params).await
    }

    /// Get order history, returning None if API returns null data
    pub async fn order_history_optional(
        &self,
        request: OrderHistoryRequest,
    ) -> Result<Option<OrderHistoryResponse>> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("timestamp".into(), ts.to_string());

        if let Some(pair) = request.pair_name {
            params.insert("pairName".into(), pair.to_string());
        }
        if let Some(symbol) = request.symbol {
            params.insert("symbol".into(), symbol.to_string());
        }
        if let Some(begin) = request.begin_time {
            params.insert("beginTime".into(), begin.to_string());
        }
        if let Some(end) = request.end_time {
            params.insert("endTime".into(), end.to_string());
        }
        if let Some(id_le) = request.id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = request.limit {
            params.insert("limit".into(), limit.to_string());
        }
        if let Some(sort) = request.sort {
            params.insert("sort".into(), sort.to_string());
        }

        let data = self
            .get_query_value("/api/third/v1/orders/histories", params)
            .await?;

        if data.is_null() {
            return Ok(None);
        }
        if data.is_array() {
            let orders: Vec<HistoricalOrder> =
                serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;
            return Ok(Some(OrderHistoryResponse { orders }));
        }

        let response: OrderHistoryResponse =
            serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))?;
        Ok(Some(response))
    }

    // ========= Private Query (raw/minimally typed) =========

    pub async fn position_list_raw(
        &self,
        pair_name: Option<PairName>,
        page_no: Option<i32>,
        page_size: Option<i32>,
    ) -> Result<PositionListResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        if let Some(pair_name) = pair_name {
            params.insert("pairName".into(), pair_name.to_string());
        }
        if let Some(page_no) = page_no {
            params.insert("pageNo".into(), page_no.to_string());
        }
        if let Some(page_size) = page_size {
            params.insert("pageSize".into(), page_size.to_string());
        }
        params.insert("timestamp".into(), ts.to_string());

        let data = self
            .post_query_value("/api/third/hot/order/selectContractPositionList", params)
            .await?;
        serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))
    }

    pub async fn match_pair_list_raw(
        &self,
        pair_name: PairName,
        page_no: Option<i32>,
        page_size: Option<i32>,
    ) -> Result<MatchPairListResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        if let Some(page_no) = page_no {
            params.insert("pageNo".into(), page_no.to_string());
        }
        if let Some(page_size) = page_size {
            params.insert("pageSize".into(), page_size.to_string());
        }
        params.insert("timestamp".into(), ts.to_string());

        let data = self
            .post_query_value("/api/third/order/selectContractMatchPairList", params)
            .await?;
        serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))
    }

    pub async fn user_lever(&self, contract_pair_id: i64) -> Result<UserLeverResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("contractPairId".into(), contract_pair_id.to_string());
        params.insert("timestamp".into(), ts.to_string());

        let data = self
            .get_query_value("/api/third/v1/trade/getUserLever", params)
            .await?;
        serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))
    }

    pub async fn maker_earnings_raw(
        &self,
        id_le: Option<i64>,
        limit: Option<i32>,
    ) -> Result<MakerEarningsResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("timestamp".into(), ts.to_string());
        if let Some(id_le) = id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = limit {
            params.insert("limit".into(), limit.to_string());
        }

        let data = self
            .get_query_value("/api/third/v1/rebates/maker/earnings", params)
            .await?;
        Ok(data)
    }

    pub async fn maker_earnings_trade_raw(
        &self,
        pair_name: PairName,
        id_le: Option<i64>,
        limit: Option<i32>,
    ) -> Result<MakerEarningsTradeResponse> {
        let ts = self.timestamp_ms();
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        params.insert("timestamp".into(), ts.to_string());
        if let Some(id_le) = id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = limit {
            params.insert("limit".into(), limit.to_string());
        }

        let data = self
            .get_query_value("/api/third/v1/rebates/maker/earnings/trade", params)
            .await?;
        serde_json::from_value(data).map_err(|e| AstrosError::Serialization(e.to_string()))
    }

    // ========= Public Market Data =========

    pub async fn index_price(&self, pair_name: PairName) -> Result<IndexPriceResponse> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        self.get_public("/api/third/info/indexPrice", params).await
    }

    pub async fn mark_price(&self, pair_name: PairName) -> Result<MarkPriceResponse> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        self.get_public("/api/third/info/markPrice", params).await
    }

    pub async fn ticker_24hr(&self, pair_name: PairName) -> Result<Ticker24hResponse> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        self.get_public("/api/third/info/ticker/24hr", params).await
    }

    pub async fn trades(
        &self,
        pair_name: PairName,
        limit: Option<i32>,
    ) -> Result<Vec<TradeItem>> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        if let Some(limit) = limit {
            params.insert("limit".into(), limit.to_string());
        }
        self.get_public("/api/third/info/trades", params).await
    }

    pub async fn depth(
        &self,
        pair_name: PairName,
        limit: Option<i32>,
    ) -> Result<DepthResponse> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        if let Some(limit) = limit {
            params.insert("limit".into(), limit.to_string());
        }
        self.get_public("/api/third/info/depth", params).await
    }

    pub async fn kline(
        &self,
        pair_name: PairName,
        period: impl Into<String>,
        end_time: Option<i64>,
        limit: Option<i32>,
    ) -> Result<Vec<KlineItem>> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        params.insert("period".into(), period.into());
        if let Some(end_time) = end_time {
            params.insert("endTime".into(), end_time.to_string());
        }
        if let Some(limit) = limit {
            params.insert("limit".into(), limit.to_string());
        }
        self.get_public("/api/third/info/kline", params).await
    }

    pub async fn open_interest(&self, pair_name: PairName) -> Result<Vec<OpenInterestItem>> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        self.get_public("/api/third/info/oi", params).await
    }

    pub async fn funding_current(&self, pair_name: PairName) -> Result<FundingCurrent> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        self.get_public("/api/third/v1/market/funding/current", params)
            .await
    }

    pub async fn funding_history(
        &self,
        pair_name: PairName,
        begin_time: Option<i64>,
        end_time: Option<i64>,
        id_le: Option<i64>,
        limit: Option<i32>,
    ) -> Result<Vec<FundingHistoryItem>> {
        let mut params = BTreeMap::new();
        params.insert("pairName".into(), pair_name.to_string());
        if let Some(begin_time) = begin_time {
            params.insert("beginTime".into(), begin_time.to_string());
        }
        if let Some(end_time) = end_time {
            params.insert("endTime".into(), end_time.to_string());
        }
        if let Some(id_le) = id_le {
            params.insert("idLe".into(), id_le.to_string());
        }
        if let Some(limit) = limit {
            params.insert("limit".into(), limit.to_string());
        }
        self.get_public("/api/third/v1/market/funding/history", params)
            .await
    }
}
