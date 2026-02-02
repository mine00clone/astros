//! WebSocket client with auto-reconnection and subscription restoration

use astros_error::{AstrosError, Result};
use astros_signing::sign_websocket_timestamp;
use astros_types::websocket::*;
use futures::{SinkExt, StreamExt};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use tokio::time::sleep;
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug, Clone)]
pub enum Subscription {
    Account { symbol: String },
    Entrust { pair: String },
    Position { pair: String },
    DealUser { pair: String },
    PublicKline { pair: String, period: String },
    PublicDepth { pair: String },
    PublicTrade { pair: String, period: String },
}

#[derive(Debug, Clone)]
pub enum WsEvent {
    Account(AccountEvent),
    Entrust(EntrustEvent),
    Position(PositionEvent),
    DealUser(DealUserEvent),
    PublicKline(Vec<KlineEvent>),
    PublicDepth(DepthEvent),
    PublicTrade(Vec<TradeEvent>),
    Ack(WsMessage),
    Raw(serde_json::Value),
    Error(String),
    Disconnected,
    Reconnecting,
    Reconnected,
}

pub struct WsClient {
    ws_url: String,
    api_key: String,
    api_secret: String,
    subscriptions: Arc<parking_lot::Mutex<Vec<Subscription>>>,
    event_tx: mpsc::Sender<WsEvent>,
    /// Server time offset: server_time_ms - local_time_ms
    time_offset_ms: std::sync::Arc<std::sync::atomic::AtomicI64>,
}

impl WsClient {
    pub fn new(
        ws_url: String,
        api_key: String,
        api_secret: String,
        event_tx: mpsc::Sender<WsEvent>,
    ) -> Self {
        Self {
            ws_url,
            api_key,
            api_secret,
            subscriptions: Arc::new(parking_lot::Mutex::new(Vec::new())),
            event_tx,
            time_offset_ms: std::sync::Arc::new(std::sync::atomic::AtomicI64::new(0)),
        }
    }

    pub fn with_time_offset(
        ws_url: String,
        api_key: String,
        api_secret: String,
        event_tx: mpsc::Sender<WsEvent>,
        time_offset_ms: i64,
    ) -> Self {
        Self {
            ws_url,
            api_key,
            api_secret,
            subscriptions: Arc::new(parking_lot::Mutex::new(Vec::new())),
            event_tx,
            time_offset_ms: std::sync::Arc::new(std::sync::atomic::AtomicI64::new(time_offset_ms)),
        }
    }

    pub fn set_time_offset(&self, offset_ms: i64) {
        self.time_offset_ms.store(offset_ms, std::sync::atomic::Ordering::Relaxed);
    }

    fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }

    fn build_subscribe_msg(&self, sub: &Subscription) -> serde_json::Value {
        let local_ts = Self::now_ms();
        let offset = self.time_offset_ms.load(std::sync::atomic::Ordering::Relaxed);
        let ts = local_ts + offset;
        let sig = sign_websocket_timestamp(&ts.to_string(), &self.api_secret);

        eprintln!("[DEBUG] Building subscribe msg - local_ts: {}, offset: {}, adjusted_ts: {}, signature: {}",
                  local_ts, offset, ts, sig);

        match sub {
            Subscription::Account { symbol } => json!({
                "symbol": symbol,
                "method": "SUBSCRIBE",
                "event": "api_account",
                "apiKey": self.api_key,
                "timestamp": ts,
                "signature": sig
            }),
            Subscription::Entrust { pair } => json!({
                "pair": pair,
                "method": "SUBSCRIBE",
                "event": "api_entrust",
                "apiKey": self.api_key,
                "timestamp": ts,
                "signature": sig
            }),
            Subscription::Position { pair } => json!({
                "pair": pair,
                "method": "SUBSCRIBE",
                "event": "api_position",
                "apiKey": self.api_key,
                "timestamp": ts,
                "signature": sig
            }),
            Subscription::DealUser { pair } => json!({
                "pair": pair,
                "method": "SUBSCRIBE",
                "event": "api_deal_user",
                "apiKey": self.api_key,
                "timestamp": ts,
                "signature": sig
            }),
            Subscription::PublicKline { pair, period } => json!({
                "pair": pair,
                "period": period,
                "method": "SUBSCRIBE",
                "event": "api_kline",
                "timestamp": ts
            }),
            Subscription::PublicDepth { pair } => json!({
                "pair": pair,
                "method": "SUBSCRIBE",
                "event": "api_depth",
                "timestamp": ts
            }),
            Subscription::PublicTrade { pair, period } => json!({
                "pair": pair,
                "period": period,
                "method": "SUBSCRIBE",
                "event": "api_trade",
                "timestamp": ts
            }),
        }
    }

    pub fn add_subscription(&self, sub: Subscription) {
        self.subscriptions.lock().push(sub);
    }

    pub async fn start(self: Arc<Self>) {
        let mut backoff = Duration::from_millis(100);
        let max_backoff = Duration::from_secs(30);

        loop {
            match self.clone().run_connection().await {
                Ok(()) => {
                    backoff = Duration::from_millis(100);
                }
                Err(e) => {
                    let _ = self.event_tx.send(WsEvent::Error(e.to_string())).await;
                    let _ = self.event_tx.send(WsEvent::Disconnected).await;
                }
            }

            let _ = self.event_tx.send(WsEvent::Reconnecting).await;
            sleep(backoff).await;
            backoff = (backoff * 2).min(max_backoff);
        }
    }

    async fn run_connection(self: Arc<Self>) -> Result<()> {
        // Build WebSocket request with browser-like headers to bypass CloudFront/WAF
        use tokio_tungstenite::tungstenite::client::IntoClientRequest;

        let mut request = self.ws_url.as_str().into_client_request()
            .map_err(|e| AstrosError::WebSocket(e.to_string()))?;

        request.headers_mut().insert(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
                .parse()
                .unwrap(),
        );
        request.headers_mut().insert(
            "Origin",
            "https://astros.ag".parse().unwrap(),
        );
        request.headers_mut().insert(
            "Accept-Language",
            "en-US,en;q=0.9".parse().unwrap(),
        );
        request.headers_mut().insert(
            "Cache-Control",
            "no-cache".parse().unwrap(),
        );
        request.headers_mut().insert(
            "Pragma",
            "no-cache".parse().unwrap(),
        );

        let (ws_stream, _) = tokio_tungstenite::connect_async(request)
            .await
            .map_err(|e| AstrosError::WebSocket(e.to_string()))?;

        let (mut write, mut read) = ws_stream.split();

        // Send subscriptions
        let subs = self.subscriptions.lock().clone();
        for sub in &subs {
            let msg = self.build_subscribe_msg(sub);
            let msg_str = msg.to_string();
            eprintln!("[DEBUG] Sending subscription: {}", msg_str);
            write
                .send(Message::Text(msg_str))
                .await
                .map_err(|e| AstrosError::WebSocket(e.to_string()))?;
        }

        let _ = self.event_tx.send(WsEvent::Reconnected).await;

        // Read loop
        while let Some(msg_result) = read.next().await {
            let msg = msg_result.map_err(|e| AstrosError::WebSocket(e.to_string()))?;

            match msg {
                Message::Text(text) => {
                    if let Err(e) = self.handle_text_message(&text).await {
                        let _ = self
                            .event_tx
                            .send(WsEvent::Error(format!("Parse error: {}", e)))
                            .await;
                    }
                }
                Message::Ping(data) => {
                    write
                        .send(Message::Pong(data))
                        .await
                        .map_err(|e| AstrosError::WebSocket(e.to_string()))?;
                }
                Message::Close(_) => {
                    return Err(AstrosError::WebSocket("Connection closed".into()));
                }
                _ => {}
            }
        }

        Err(AstrosError::WebSocket("Stream ended".into()))
    }

    async fn handle_text_message(&self, text: &str) -> Result<()> {
        let val: serde_json::Value = serde_json::from_str(text)?;

        let event = val
            .get("event")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        // Handle acknowledgments
        if event.ends_with("_res") {
            match serde_json::from_value::<WsMessage>(val.clone()) {
                Ok(ack) => {
                    let _ = self.event_tx.send(WsEvent::Ack(ack)).await;
                }
                Err(e) => {
                    self.emit_parse_error(event, &val, &e.to_string()).await;
                }
            }
            return Ok(());
        }

        // Handle data events
        match event {
            "api_account" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => match serde_json::from_value::<AccountEvent>(data_val) {
                        Ok(data) => {
                            let _ = self.event_tx.send(WsEvent::Account(data)).await;
                        }
                        Err(e) => {
                            self.emit_parse_error(event, &val, &e.to_string()).await;
                        }
                    },
                    None => {}
                }
            }
            "api_entrust" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => match serde_json::from_value::<EntrustEvent>(data_val) {
                        Ok(data) => {
                            let _ = self.event_tx.send(WsEvent::Entrust(data)).await;
                        }
                        Err(e) => {
                            self.emit_parse_error(event, &val, &e.to_string()).await;
                        }
                    },
                    None => {}
                }
            }
            "api_position" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => match serde_json::from_value::<PositionEvent>(data_val) {
                        Ok(data) => {
                            let _ = self.event_tx.send(WsEvent::Position(data)).await;
                        }
                        Err(e) => {
                            self.emit_parse_error(event, &val, &e.to_string()).await;
                        }
                    },
                    None => {}
                }
            }
            "api_deal_user" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => match serde_json::from_value::<DealUserEvent>(data_val) {
                        Ok(data) => {
                            let _ = self.event_tx.send(WsEvent::DealUser(data)).await;
                        }
                        Err(e) => {
                            self.emit_parse_error(event, &val, &e.to_string()).await;
                        }
                    },
                    None => {}
                }
            }
            "api_kline" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => {
                        if let Ok(items) = serde_json::from_value::<Vec<KlineEvent>>(data_val.clone()) {
                            let _ = self.event_tx.send(WsEvent::PublicKline(items)).await;
                        } else if let Ok(item) = serde_json::from_value::<KlineEvent>(data_val) {
                            let _ = self.event_tx.send(WsEvent::PublicKline(vec![item])).await;
                        } else {
                            self.emit_parse_error(event, &val, "invalid kline payload").await;
                        }
                    }
                    None => {}
                }
            }
            "api_depth" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => match serde_json::from_value::<DepthEvent>(data_val) {
                        Ok(data) => {
                            let _ = self.event_tx.send(WsEvent::PublicDepth(data)).await;
                        }
                        Err(e) => {
                            self.emit_parse_error(event, &val, &e.to_string()).await;
                        }
                    },
                    None => {}
                }
            }
            "api_trade" => {
                match self.require_data(event, &val).await {
                    Some(data_val) => {
                        if let Ok(items) = serde_json::from_value::<Vec<TradeEvent>>(data_val.clone()) {
                            let _ = self.event_tx.send(WsEvent::PublicTrade(items)).await;
                        } else if let Ok(item) = serde_json::from_value::<TradeEvent>(data_val) {
                            let _ = self.event_tx.send(WsEvent::PublicTrade(vec![item])).await;
                        } else {
                            self.emit_parse_error(event, &val, "invalid trade payload").await;
                        }
                    }
                    None => {}
                }
            }
            _ => {
                let _ = self.event_tx.send(WsEvent::Raw(val)).await;
            }
        }

        Ok(())
    }

    async fn require_data(
        &self,
        event: &str,
        val: &serde_json::Value,
    ) -> Option<serde_json::Value> {
        match val.get("data").cloned() {
            Some(data_val) => Some(data_val),
            None => {
                self.emit_parse_error(event, val, "missing data field").await;
                None
            }
        }
    }

    async fn emit_parse_error(&self, event: &str, val: &serde_json::Value, message: &str) {
        let _ = self.event_tx.send(WsEvent::Raw(val.clone())).await;
        let _ = self
            .event_tx
            .send(WsEvent::Error(format!(
                "WS parse error for event '{}': {}",
                event, message
            )))
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use tokio::sync::mpsc;

    #[test]
    fn test_depth_event_deserialize() {
        let json = r#"{
            "asks": [{"price": "77494.25", "quantity": "1.2772"}],
            "bids": [{"price": "77488.04", "quantity": "1.2667"}],
            "timestamp": 1769964028610
        }"#;

        let event: DepthEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.asks.len(), 1);
        assert_eq!(event.bids.len(), 1);
        assert_eq!(event.asks[0].price, Decimal::from_str_exact("77494.25").unwrap());
        assert_eq!(event.bids[0].quantity, Decimal::from_str_exact("1.2667").unwrap());
    }

    #[tokio::test]
    async fn missing_data_emits_error_and_raw() {
        let (tx, mut rx) = mpsc::channel(10);
        let client = WsClient::new(
            "wss://example.invalid".to_string(),
            "key".to_string(),
            "secret".to_string(),
            tx,
        );

        client
            .handle_text_message(r#"{"event":"api_account"}"#)
            .await
            .unwrap();

        let mut saw_raw = false;
        let mut saw_error = false;
        for _ in 0..2 {
            if let Some(ev) = rx.recv().await {
                match ev {
                    WsEvent::Raw(_) => saw_raw = true,
                    WsEvent::Error(_) => saw_error = true,
                    _ => {}
                }
            }
        }

        assert!(saw_raw && saw_error);
    }
}
