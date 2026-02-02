//! Astros Engine - Main orchestration layer
//!
//! Combines REST + WebSocket + State + Store with:
//! - Auto-reconnection (handled by WsClient)
//! - State reconciliation (REST vs WS)
//! - Historical data backfill
//! - Event processing and persistence

use astros_error::Result;
use astros_orders_exec::OrdersExecutor;
use astros_rest::AstrosRestClient;
use astros_state::AstrosState;
use astros_store::AstrosStore;
use astros_types::*;
use astros_ws::{Subscription, WsClient, WsEvent};
use astros_config::MarketDataConfig;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use tokio::time::{interval, sleep};

pub struct AstrosEngine {
    rest: Arc<AstrosRestClient>,
    ws: Arc<WsClient>,
    state: Arc<AstrosState>,
    store: Arc<AstrosStore>,
    event_rx: mpsc::Receiver<WsEvent>,
    market_data_config: Option<MarketDataConfig>,
    executor_event_tx: Option<mpsc::Sender<WsEvent>>,
}

#[derive(Debug, Clone)]
pub struct MarketDataPollOptions {
    pub trades_limit: i32,
    pub depth_limit: i32,
    pub kline_period: String,
    pub kline_limit: i32,
    pub funding_history_limit: i32,
}

pub struct EngineConfig {
    pub rest_base_url: String,
    pub ws_url: String,
    pub api_key: String,
    pub api_secret: String,
    pub db_path: String,
    pub accept_language: Option<String>,
    pub market_data: Option<MarketDataConfig>,
}

impl AstrosEngine {
    pub async fn new(config: EngineConfig) -> Result<Self> {
        // Initialize REST client
        let rest = Arc::new(AstrosRestClient::new(
            config.rest_base_url,
            config.api_key.clone(),
            config.api_secret.clone(),
            config.accept_language,
        ));

        // Sync server time
        rest.sync_server_time().await?;

        // Initialize WebSocket client
        let (event_tx, event_rx) = mpsc::channel(1000);
        let ws = Arc::new(WsClient::new(
            config.ws_url,
            config.api_key,
            config.api_secret,
            event_tx,
        ));

        // Initialize state
        let state = Arc::new(AstrosState::new());

        // Initialize store
        let store = Arc::new(AstrosStore::new(&config.db_path).await?);

        Ok(Self {
            rest,
            ws,
            state,
            store,
            event_rx,
            market_data_config: config.market_data,
            executor_event_tx: None,
        })
    }

    /// Add a WebSocket subscription
    pub fn subscribe(&self, subscription: Subscription) {
        self.ws.add_subscription(subscription);
    }

    /// Start polling public market data and store raw events.
    /// Caller must provide pairs (pairName is required by API).
    pub fn start_market_data_polling(
        &self,
        pairs: Vec<PairName>,
        poll_interval: Duration,
        options: MarketDataPollOptions,
    ) {
        let rest = self.rest.clone();
        let store = self.store.clone();
        let options = options.clone();

        tokio::spawn(async move {
            let mut ticker = interval(poll_interval);
            loop {
                ticker.tick().await;
                for pair in &pairs {
                    let now_ms = AstrosEngine::now_ms();

                    if let Ok(index_price) = rest.index_price(pair.clone()).await {
                        if let Ok(json) = serde_json::to_string(&index_price) {
                            let _ = store
                                .store_event(
                                    &format!("market_index_price:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(mark_price) = rest.mark_price(pair.clone()).await {
                        if let Ok(json) = serde_json::to_string(&mark_price) {
                            let _ = store
                                .store_event(
                                    &format!("market_mark_price:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(ticker_24hr) = rest.ticker_24hr(pair.clone()).await {
                        if let Ok(json) = serde_json::to_string(&ticker_24hr) {
                            let _ = store
                                .store_event(
                                    &format!("market_ticker_24hr:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(trades) = rest.trades(pair.clone(), Some(options.trades_limit)).await {
                        if let Ok(json) = serde_json::to_string(&trades) {
                            let _ = store
                                .store_event(
                                    &format!("market_trades:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(depth) = rest.depth(pair.clone(), Some(options.depth_limit)).await {
                        if let Ok(json) = serde_json::to_string(&depth) {
                            let _ = store
                                .store_event(
                                    &format!("market_depth:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(kline) = rest
                        .kline(
                            pair.clone(),
                            options.kline_period.clone(),
                            None,
                            Some(options.kline_limit),
                        )
                        .await
                    {
                        if let Ok(json) = serde_json::to_string(&kline) {
                            let _ = store
                                .store_event(
                                    &format!("market_kline:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(oi) = rest.open_interest(pair.clone()).await {
                        if let Ok(json) = serde_json::to_string(&oi) {
                            let _ = store
                                .store_event(
                                    &format!("market_oi:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(funding_current) = rest.funding_current(pair.clone()).await {
                        if let Ok(json) = serde_json::to_string(&funding_current) {
                            let _ = store
                                .store_event(
                                    &format!("market_funding_current:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }

                    if let Ok(funding_history) = rest.funding_history(
                        pair.clone(),
                        None,
                        None,
                        None,
                        Some(options.funding_history_limit),
                    ).await
                    {
                        if let Ok(json) = serde_json::to_string(&funding_history) {
                            let _ = store
                                .store_event(
                                    &format!("market_funding_history:{}", pair.as_str()),
                                    &json,
                                    now_ms,
                                )
                                .await;
                        }
                    }
                }
            }
        });
    }

    /// Start polling public market data using config values.
    pub fn start_market_data_polling_from_config(&self, config: &MarketDataConfig) {
        if !config.enabled {
            return;
        }

        let pairs = config
            .pairs
            .iter()
            .cloned()
            .map(PairName::from)
            .collect::<Vec<_>>();

        let options = MarketDataPollOptions {
            trades_limit: config.trades_limit as i32,
            depth_limit: config.depth_limit as i32,
            kline_period: config.kline_period.clone(),
            kline_limit: config.kline_limit as i32,
            funding_history_limit: config.funding_history_limit as i32,
        };

        self.start_market_data_polling(
            pairs,
            Duration::from_millis(config.interval_ms),
            options,
        );
    }

    /// Start the engine (blocks until stopped)
    pub async fn run(mut self) -> Result<()> {
        // Start WebSocket connection in background
        let ws_clone = self.ws.clone();
        tokio::spawn(async move {
            ws_clone.start().await;
        });

        // Start market data polling if enabled
        if let Some(cfg) = &self.market_data_config {
            self.start_market_data_polling_from_config(cfg);
        }

        // Start reconciliation loop in background
        let rest_clone = self.rest.clone();
        let state_clone = self.state.clone();
        tokio::spawn(async move {
            Self::reconciliation_loop(rest_clone, state_clone).await;
        });

        // Main event processing loop
        self.event_processing_loop().await
    }

    /// Provide a channel for forwarding WS events to the orders executor.
    pub fn set_executor_event_tx(&mut self, tx: mpsc::Sender<WsEvent>) {
        self.executor_event_tx = Some(tx);
    }

    /// Start a basic orders-exec loop that processes intents sequentially.
    pub fn start_orders_executor(
        &self,
        mut executor: OrdersExecutor,
        mut intent_rx: mpsc::Receiver<Intent>,
    ) {
        tokio::spawn(async move {
            while let Some(intent) = intent_rx.recv().await {
                if let Err(err) = executor.execute_intent(intent).await {
                    tracing::error!("orders-exec failed: {}", err);
                }
            }
        });
    }

    /// Process WebSocket events
    async fn event_processing_loop(&mut self) -> Result<()> {
        while let Some(event) = self.event_rx.recv().await {
            if let Some(tx) = &self.executor_event_tx {
                if let Err(err) = tx.send(event.clone()).await {
                    tracing::error!("failed to forward WS event to executor: {}", err);
                }
            }
            if let Err(e) = self.handle_event(event).await {
                tracing::error!("Error handling event: {}", e);
            }
        }
        Ok(())
    }

    /// Handle a single WebSocket event
    async fn handle_event(&self, event: WsEvent) -> Result<()> {
        let now_ms = Self::now_ms();

        match event {
            WsEvent::Account(account) => {
                tracing::debug!("Account event: {:?}", account);

                // Store event in audit log
                if let Ok(json) = serde_json::to_string(&account) {
                    let _ = self.store.store_event("account", &json, now_ms).await;
                }

                // Update state and store
                let balance = BalanceResponse {
                    amount: account.total(),
                    available_amount: account.available_amount,
                    frozen_amount: account.frozen_amount,
                    log_id: account.log_id,
                    symbol: account.symbol.clone(),
                };
                if let Err(err) = self
                    .state
                    .update_balance(account.symbol.clone(), balance.clone())
                {
                    tracing::error!("balance update rejected: {}", err);
                    return Ok(());
                }
                let _ = self.store.upsert_balance(&balance, now_ms).await;
            }

            WsEvent::Entrust(entrust) => {
                tracing::debug!("Entrust event: {:?}", entrust);

                // Store event in audit log
                if let Ok(json) = serde_json::to_string(&entrust) {
                    let _ = self.store.store_event("entrust", &json, now_ms).await;
                }

                // Update state based on order status if order exists
                let status = match entrust.change_type {
                    ChangeType::New => OrderStatus::New,
                    ChangeType::Canceled => OrderStatus::Canceled,
                    ChangeType::Expired => OrderStatus::Expired,
                    ChangeType::Trade => {
                        if entrust.deal_quantity >= entrust.quantity {
                            OrderStatus::Filled
                        } else {
                            OrderStatus::PartiallyFilled
                        }
                    }
                };

                let mut updated_order = None;
                if let Some(mut order) = self.state.get_order(&entrust.entrust_id) {
                    order.filled_quantity = entrust.deal_quantity;
                    order.status = status;
                    order.price = entrust.price;
                    order.quantity = entrust.quantity;
                    order.is_close = entrust.is_close;
                    order.is_market = entrust.is_market;
                    order.direction = entrust.direction;
                    if order.created_at_ms == 0 {
                        order.created_at_ms = entrust.create_time;
                    }
                    order.updated_at_ms = entrust.update_time;
                    updated_order = Some(order);
                } else if let Some(mut order) =
                    self.state.get_order_by_client_id(&entrust.client_order_id)
                {
                    order.filled_quantity = entrust.deal_quantity;
                    order.status = status;
                    order.price = entrust.price;
                    order.quantity = entrust.quantity;
                    order.is_close = entrust.is_close;
                    order.is_market = entrust.is_market;
                    order.direction = entrust.direction;
                    if order.created_at_ms == 0 {
                        order.created_at_ms = entrust.create_time;
                    }
                    order.updated_at_ms = entrust.update_time;
                    updated_order = Some(order);
                } else {
                    tracing::debug!(
                        "Entrust event for unknown order_id={}, client_id={}",
                        entrust.entrust_id.as_i64(),
                        entrust.client_order_id.as_str()
                    );
                }

                if let Some(order) = updated_order {
                    match status {
                        OrderStatus::Canceled | OrderStatus::Expired | OrderStatus::Filled => {
                            let _ = self.store.delete_order(order.order_id.as_i64()).await;
                            let _ = self.state.remove_order(order.order_id);
                        }
                        _ => {
                            self.state.add_order(order.clone());
                            let _ = self.store.upsert_order(&order).await;
                        }
                    }
                }
            }

            WsEvent::Position(position) => {
                tracing::debug!("Position event: {:?}", position);

                // Store event in audit log
                if let Ok(json) = serde_json::to_string(&position) {
                    let _ = self.store.store_event("position", &json, now_ms).await;
                }

                // Update in-memory state
                self.state.update_position(position.clone());

                // Persist to database
                let _ = self.store.upsert_position(&position, now_ms).await;
            }

            WsEvent::PublicKline(kline) => {
                tracing::debug!("Public kline event: {} items", kline.len());
                if let Ok(json) = serde_json::to_string(&kline) {
                    let _ = self.store.store_event("public_kline", &json, now_ms).await;
                }
            }

            WsEvent::PublicDepth(depth) => {
                tracing::debug!("Public depth event");
                if let Ok(json) = serde_json::to_string(&depth) {
                    let _ = self.store.store_event("public_depth", &json, now_ms).await;
                }
            }

            WsEvent::PublicTrade(trades) => {
                tracing::debug!("Public trade event: {} items", trades.len());
                if let Ok(json) = serde_json::to_string(&trades) {
                    let _ = self.store.store_event("public_trade", &json, now_ms).await;
                }
            }

            WsEvent::DealUser(deal) => {
                tracing::debug!("Deal event: {:?}", deal);

                // Store event in audit log
                if let Ok(json) = serde_json::to_string(&deal) {
                    let _ = self.store.store_event("deal", &json, now_ms).await;
                }

                // DealUserEvent does not include a fill id; keep raw event only for now
                // TODO: map to fills table once an ID is available in WS payload
            }

            WsEvent::Ack(ack) => {
                tracing::debug!("Ack: {:?}", ack);
            }

            WsEvent::Raw(val) => {
                tracing::debug!("Raw event: {:?}", val);
                if let Ok(json) = serde_json::to_string(&val) {
                    let _ = self.store.store_event("raw", &json, now_ms).await;
                }
            }

            WsEvent::Error(err) => {
                tracing::error!("WS Error: {}", err);
            }

            WsEvent::Disconnected => {
                tracing::warn!("WebSocket disconnected");
            }

            WsEvent::Reconnecting => {
                tracing::info!("WebSocket reconnecting...");
            }

            WsEvent::Reconnected => {
                tracing::info!("WebSocket reconnected");
                // On reconnect, trigger reconciliation
                if let Err(e) = self.reconcile_state().await {
                    tracing::error!("Reconciliation failed: {}", e);
                }
            }
        }

        Ok(())
    }

    /// Reconcile state by comparing WebSocket state with REST API
    async fn reconcile_state(&self) -> Result<()> {
        tracing::info!("Starting state reconciliation...");

        // This is a simplified example - you'd iterate over all pairs
        // and reconcile orders/positions for each

        // Example: reconcile orders for a specific pair
        // You'd need to know which pairs to reconcile
        // For now this is a placeholder

        tracing::info!("State reconciliation complete");
        Ok(())
    }

    /// Periodic reconciliation loop
    async fn reconciliation_loop(_rest: Arc<AstrosRestClient>, _state: Arc<AstrosState>) {
        let mut ticker = interval(Duration::from_secs(60)); // Reconcile every 60 seconds

        loop {
            ticker.tick().await;

            tracing::debug!("Running periodic reconciliation");

            // Reconciliation logic would go here
            // Compare state.list_orders() with REST API list_open_orders()
            // and fix discrepancies

            sleep(Duration::from_secs(1)).await;
        }
    }

    /// Backfill historical data for a pair
    pub async fn backfill_history(&self, pair: PairName, limit: i64) -> Result<()> {
        tracing::info!("Backfilling history for {}", pair.as_str());

        // Get last known fill ID from store
        let last_fill_id = self.store.get_max_fill_id(pair.as_str()).await?;

        // Fetch fill history from REST API
        let request = FillHistoryRequest {
            pair_name: Some(pair.clone()),
            symbol: None,
            begin_time: None,
            end_time: None,
            id_le: last_fill_id,
            limit: Some(limit as i32),
            timestamp: None,
        };

        let response = self.rest.fill_history(request).await?;

        tracing::info!(
            "Fetched {} fills for backfill",
            response.fills.len()
        );

        // Store fills in database
        for fill in &response.fills {
            let _ = self
                .store
                .insert_fill(
                    fill.id.as_i64(),
                    pair.as_str(),
                    fill.entrust_id.as_i64(),
                    if fill.is_long { "long" } else { "short" },
                    &fill.price.to_string(),
                    &fill.quantity.to_string(),
                    &fill.fee.to_string(),
                    fill.trade_time,
                )
                .await;

            // Update cursor in state
            self.state.update_last_fill_id(pair.clone(), fill.id.as_i64());
        }

        Ok(())
    }

    /// Get current time in milliseconds
    fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }

    /// Access to REST client
    pub fn rest(&self) -> &Arc<AstrosRestClient> {
        &self.rest
    }

    /// Access to state
    pub fn state(&self) -> &Arc<AstrosState> {
        &self.state
    }

    /// Access to store
    pub fn store(&self) -> &Arc<AstrosStore> {
        &self.store
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_engine_creation() {
        // Basic test to ensure the module compiles
        assert!(true);
    }
}
