//! Order-related types and structures.

use crate::enums::{Direction, MatchType, OrderStatus, PositionType, TriggerType};
use crate::primitives::{ClientOrderId, OrderId, PairName};
use crate::serde_helpers::{
    deserialize_decimal, deserialize_decimal_option, deserialize_timestamp_option,
    serialize_decimal, serialize_decimal_option,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Create order request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderRequest {
    /// Trading pair (e.g., "ETH-USD")
    pub pair_name: PairName,

    /// Order price (ignored if isMarket=true)
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub price: Decimal,

    /// Order quantity
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub quantity: Decimal,

    /// Leverage (e.g., 20)
    pub lever: i32,

    /// true = LONG, false = SHORT
    pub is_long: bool,

    /// true = market order, false = limit order
    pub is_market: bool,

    /// Position type (3 = one-way isolated, 4 = one-way cross)
    pub position_type: PositionType,

    /// Match type (1=GTC, 2=IOC, 3=FOK, 4=POST_ONLY)
    pub match_type: MatchType,

    /// Client order ID (user-generated unique identifier)
    pub client_order_id: ClientOrderId,

    /// Timestamp (milliseconds)
    pub timestamp: i64,

    /// true = close position order, false = open position order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_close: Option<bool>,

    /// Trigger type (0=none, 1=current price, 2=mark price)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_type: Option<TriggerType>,

    /// Trigger price (for conditional orders)
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_decimal_option",
        serialize_with = "serialize_decimal_option",
        default
    )]
    pub trigger_price: Option<Decimal>,
}

/// Create order response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderResponse {
    /// Server-assigned order ID
    pub entrust_id: OrderId,

    /// Client order ID echoed back
    pub client_order_id: ClientOrderId,
}

/// Batch create order request (JSON body)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCreateOrderRequest {
    pub orders: Vec<CreateOrderRequest>,
}

/// Batch create response (with individual results)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCreateOrderResponse {
    pub results: Vec<BatchOrderResult>,
}

/// Individual order result in batch operation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchOrderResult {
    pub client_order_id: ClientOrderId,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entrust_id: Option<OrderId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// Cancel order request (by order ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelOrderRequest {
    pub entrust_id: OrderId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Cancel order request (by client order ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelOrderByClientIdRequest {
    pub client_order_id: ClientOrderId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Cancel order response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelOrderResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entrust_id: Option<OrderId>,
}

/// Batch cancel request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCancelRequest {
    pub entrust_ids: Vec<OrderId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Batch cancel response (with individual results)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCancelResponse {
    pub results: Vec<CancelResult>,
}

/// Individual cancel result in batch operation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelResult {
    pub entrust_id: OrderId,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// Cancel all orders request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelAllRequest {
    /// Optional: specific pair (cancels all pairs if not specified)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_name: Option<PairName>,

    /// Optional: specific direction (cancels both if not specified)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_long: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Cancel all response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelAllResponse {
    pub canceled_count: i32,
}

/// Query order request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryOrderRequest {
    pub entrust_id: OrderId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Query order response (detailed order info)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryOrderResponse {
    pub entrust_id: OrderId,
    pub client_order_id: ClientOrderId,
    pub pair_name: PairName,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub price: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub quantity: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub deal_quantity: Decimal,

    /// Order status (0=new, 1=active, 2=filled, 3=canceled, 4=expired, 5=partially filled)
    pub status: OrderStatus,

    pub is_long: bool,
    pub is_market: bool,
    pub is_close: bool,
    pub match_type: MatchType,
    pub position_type: PositionType,

    #[serde(deserialize_with = "deserialize_timestamp_option", default)]
    pub create_time: Option<i64>,

    #[serde(deserialize_with = "deserialize_timestamp_option", default)]
    pub update_time: Option<i64>,
}

/// List open orders request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListOrdersRequest {
    pub pair_name: PairName,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_no: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_timestamp: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_timestamp: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// List open orders response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListOrdersResponse {
    pub orders: Vec<QueryOrderResponse>,
    pub total: i32,
}

/// Order view for application use (combines REST and WS data)
#[derive(Debug, Clone)]
pub struct OrderView {
    pub order_id: OrderId,
    pub client_order_id: ClientOrderId,
    pub pair: PairName,
    pub direction: Direction,
    pub is_close: bool,
    pub is_market: bool,
    pub match_type: MatchType,
    pub position_type: PositionType,
    pub price: Decimal,
    pub quantity: Decimal,
    pub filled_quantity: Decimal,
    pub status: OrderStatus,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl OrderView {
    pub fn from_query_response(response: QueryOrderResponse) -> Self {
        Self {
            order_id: response.entrust_id,
            client_order_id: response.client_order_id,
            pair: response.pair_name,
            direction: Direction::from_bool(response.is_long),
            is_close: response.is_close,
            is_market: response.is_market,
            match_type: response.match_type,
            position_type: response.position_type,
            price: response.price,
            quantity: response.quantity,
            filled_quantity: response.deal_quantity,
            status: response.status,
            created_at_ms: response.create_time.unwrap_or(0),
            updated_at_ms: response.update_time.unwrap_or(0),
        }
    }

    pub fn is_fully_filled(&self) -> bool {
        self.filled_quantity >= self.quantity
    }

    pub fn is_partially_filled(&self) -> bool {
        self.filled_quantity > Decimal::ZERO && self.filled_quantity < self.quantity
    }

    pub fn remaining_quantity(&self) -> Decimal {
        (self.quantity - self.filled_quantity).max(Decimal::ZERO)
    }

    pub fn fill_percentage(&self) -> Decimal {
        if self.quantity == Decimal::ZERO {
            Decimal::ZERO
        } else {
            (self.filled_quantity / self.quantity) * Decimal::from(100)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_create_order_request_serialize() {
        let req = CreateOrderRequest {
            pair_name: PairName::from("ETH-USD"),
            price: Decimal::from_str("3500").unwrap(),
            quantity: Decimal::from_str("0.02").unwrap(),
            lever: 20,
            is_long: false,
            is_market: true,
            position_type: PositionType::OneWayIsolated,
            match_type: MatchType::Ioc,
            client_order_id: ClientOrderId::from("1714967864706"),
            timestamp: 1714967864706,
            is_close: None,
            trigger_type: None,
            trigger_price: None,
        };

        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"pairName\":\"ETH-USD\""));
        assert!(json.contains("\"price\":\"3500\""));
        assert!(json.contains("\"quantity\":\"0.02\""));
        assert!(json.contains("\"isLong\":false"));
        assert!(json.contains("\"isMarket\":true"));
    }

    #[test]
    fn test_order_view_calculations() {
        let view = OrderView {
            order_id: OrderId::new(123),
            client_order_id: ClientOrderId::from("test-1"),
            pair: PairName::from("ETH-USD"),
            direction: Direction::Long,
            is_close: false,
            is_market: false,
            match_type: MatchType::Gtc,
            position_type: PositionType::OneWayIsolated,
            price: Decimal::from_str("3500").unwrap(),
            quantity: Decimal::from_str("1.0").unwrap(),
            filled_quantity: Decimal::from_str("0.5").unwrap(),
            status: OrderStatus::Active,
            created_at_ms: 1000000,
            updated_at_ms: 1000000,
        };

        assert!(view.is_partially_filled());
        assert!(!view.is_fully_filled());
        assert_eq!(view.remaining_quantity(), Decimal::from_str("0.5").unwrap());
        assert_eq!(view.fill_percentage(), Decimal::from(50));
    }
}
