//! Types for the orders execution pipeline.

use astros_types::{
    CreateOrderRequest, CreateOrderResponse, Execution, ExecutionStatus, ExecutionTimestamps,
    Intent, MarketSpec, OrderKind, PairName, PriceSpec, QtySpec,
};
use astros_types::{ClientOrderId, Direction, MatchType, PositionType, TriggerType};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ExecutorConfig {
    pub confirm_timeout_ms: u64,
    pub fallback_poll_interval_ms: u64,
    pub fallback_enabled: bool,
    pub default_leverage: i32,
    pub default_position_type: PositionType,
    pub default_match_type: MatchType,
    pub client_order_id_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct NormalizedOrder {
    pub pair: PairName,
    pub price: Decimal,
    pub quantity: Decimal,
    pub lever: i32,
    pub is_long: bool,
    pub is_market: bool,
    pub position_type: PositionType,
    pub match_type: MatchType,
    pub client_order_id: ClientOrderId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_close: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_type: Option<TriggerType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_price: Option<Decimal>,
}

impl NormalizedOrder {
    pub fn to_create_order_request(&self, timestamp_ms: i64) -> CreateOrderRequest {
        CreateOrderRequest {
            pair_name: self.pair.clone(),
            price: self.price,
            quantity: self.quantity,
            lever: self.lever,
            is_long: self.is_long,
            is_market: self.is_market,
            position_type: self.position_type,
            match_type: self.match_type,
            client_order_id: self.client_order_id.clone(),
            timestamp: timestamp_ms,
            is_close: self.is_close,
            trigger_type: self.trigger_type,
            trigger_price: self.trigger_price,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NormalizeInput<'a> {
    pub intent: &'a Intent,
    pub market_spec: &'a MarketSpec,
    pub config: &'a ExecutorConfig,
}

#[derive(Debug, Clone)]
pub struct NormalizeOutput {
    pub normalized: NormalizedOrder,
}

#[derive(Debug, Clone)]
pub struct SendOutput {
    pub request: CreateOrderRequest,
    pub ack: CreateOrderResponse,
}

#[derive(Debug, Clone)]
pub struct ConfirmOutput {
    pub ws_events: Vec<astros_types::EntrustEvent>,
    pub fallback_queries: Vec<astros_types::QueryOrderResponse>,
    pub status: ExecutionStatus,
}

pub fn init_execution(intent: &Intent, now_ms: i64) -> Execution {
    Execution {
        execution_id: astros_types::ExecutionId::new(""),
        intent_id: intent.intent_id.clone(),
        plan_id: intent.plan_id.clone(),
        client_order_id: intent.client_order_id.clone(),
        normalized_order: None,
        rest_ack: None,
        ws_events: Vec::new(),
        fallback_rest_queries: Vec::new(),
        status: ExecutionStatus::Pending,
        error_message: None,
        timestamps: ExecutionTimestamps {
            created_at_ms: now_ms,
            ack_at_ms: None,
            confirmed_at_ms: None,
            finished_at_ms: None,
        },
    }
}

pub fn normalize_supported_intent(intent: &Intent) -> bool {
    matches!(intent.order_kind, OrderKind::Market | OrderKind::Limit)
        && matches!(intent.qty_spec, QtySpec::Quantity(_) | QtySpec::Notional(_))
        && matches!(intent.price_spec, PriceSpec::Market | PriceSpec::Limit(_) | PriceSpec::Offset(_))
        && matches!(intent.direction, Direction::Long | Direction::Short)
}
