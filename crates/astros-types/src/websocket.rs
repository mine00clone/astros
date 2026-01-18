//! WebSocket message and event types.

use crate::enums::{ChangeType, Direction};
use crate::primitives::{ClientOrderId, LogId, OrderId, PairName, Symbol};
use crate::serde_helpers::{deserialize_decimal, serialize_decimal};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// WebSocket subscription request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WsAction {
    Subscribe,
    Unsubscribe,
}

/// WebSocket subscription message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsSubscription {
    pub action: WsAction,
    pub channel: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(rename = "apiKey")]
    pub api_key: String,
    pub timestamp: String,
    pub signature: String,
}

/// WebSocket message from server
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum WsMessage {
    Event(WsEvent),
    Ping { ping: i64 },
    Pong { pong: i64 },
    SubscriptionAck { action: String, channel: String },
}

/// WebSocket event wrapper
#[derive(Debug, Clone, Deserialize)]
pub struct WsEvent {
    pub channel: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub data: WsEventData,
}

/// WebSocket event data (discriminated by channel)
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum WsEventData {
    Account(AccountEvent),
    Entrust(EntrustEvent),
    Position(PositionEvent),
    DealUser(DealUserEvent),
    Depth(DepthEvent),
    Trade(TradeEvent),
    Kline(KlineEvent),
}

/// Account balance update event (channel: api_account)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountEvent {
    pub symbol: Symbol,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub available_amount: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub frozen_amount: Decimal,

    pub log_id: LogId,
}

impl AccountEvent {
    pub fn total(&self) -> Decimal {
        self.available_amount + self.frozen_amount
    }
}

/// Order/entrust update event (channel: api_entrust)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntrustEvent {
    pub entrust_id: OrderId,
    pub client_order_id: ClientOrderId,
    pub pair_name: PairName,

    /// Change type: NEW, TRADE, CANCELED, EXPIRED
    pub change_type: ChangeType,

    /// Direction: LONG or SHORT
    pub direction: Direction,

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

    /// Total filled quantity (cumulative)
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub deal_quantity: Decimal,

    /// This fill's quantity (for TRADE events)
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::deserialize_decimal_option",
        default
    )]
    pub now_deal_quantity: Option<Decimal>,

    pub is_close: bool,
    pub is_market: bool,

    pub create_time: i64,
    pub update_time: i64,
}

impl EntrustEvent {
    pub fn is_new(&self) -> bool {
        matches!(self.change_type, ChangeType::New)
    }

    pub fn is_trade(&self) -> bool {
        matches!(self.change_type, ChangeType::Trade)
    }

    pub fn is_canceled(&self) -> bool {
        matches!(self.change_type, ChangeType::Canceled)
    }

    pub fn is_expired(&self) -> bool {
        matches!(self.change_type, ChangeType::Expired)
    }

    pub fn is_fully_filled(&self) -> bool {
        self.deal_quantity >= self.quantity
    }

    pub fn is_partially_filled(&self) -> bool {
        self.deal_quantity > Decimal::ZERO && self.deal_quantity < self.quantity
    }
}

/// Position update event (channel: api_position)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionEvent {
    pub pair_name: PairName,
    pub direction: Direction,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub quantity: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub entry_price: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub unrealized_pnl: Decimal,

    pub leverage: i32,
    pub update_time: i64,
}

/// User trade/deal event (channel: api_deal_user)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DealUserEvent {
    pub entrust_id: OrderId,
    pub client_order_id: ClientOrderId,
    pub pair_name: PairName,
    pub direction: Direction,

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
    pub fee: Decimal,

    pub fee_currency: Symbol,

    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::deserialize_decimal_option",
        default
    )]
    pub realized_pnl: Option<Decimal>,

    pub is_close: bool,
    pub trade_time: i64,
}

/// Market depth event (channel: api_depth)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepthEvent {
    pub bids: Vec<PriceLevel>,
    pub asks: Vec<PriceLevel>,
    pub timestamp: i64,
}

/// Price level in order book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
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
}

/// Public trade event (channel: api_trade)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeEvent {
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

    pub direction: Direction,
    pub timestamp: i64,
}

/// Kline/candlestick event (channel: api_kline)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KlineEvent {
    pub pair_name: PairName,
    pub interval: String, // e.g., "1m", "5m", "1h"

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub open: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub high: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub low: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub close: Decimal,

    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub volume: Decimal,

    pub timestamp: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_account_event_deserialize() {
        let json = r#"{
            "symbol": "USD",
            "availableAmount": "8000.25",
            "frozenAmount": "2000.25",
            "logId": 12345
        }"#;

        let event: AccountEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.symbol.as_str(), "USD");
        assert_eq!(event.available_amount, Decimal::from_str("8000.25").unwrap());
        assert_eq!(event.frozen_amount, Decimal::from_str("2000.25").unwrap());
        assert_eq!(event.log_id.as_i64(), 12345);
        assert_eq!(event.total(), Decimal::from_str("10000.50").unwrap());
    }

    #[test]
    fn test_entrust_event() {
        let json = r#"{
            "entrustId": 123,
            "clientOrderId": "test-1",
            "pairName": "ETH-USD",
            "changeType": "TRADE",
            "direction": "LONG",
            "price": "3500",
            "quantity": "1.0",
            "dealQuantity": "0.5",
            "nowDealQuantity": "0.5",
            "isClose": false,
            "isMarket": false,
            "createTime": 1000000,
            "updateTime": 1000000
        }"#;

        let event: EntrustEvent = serde_json::from_str(json).unwrap();
        assert!(event.is_trade());
        assert!(event.is_partially_filled());
        assert!(!event.is_fully_filled());
        assert_eq!(event.direction, Direction::Long);
    }

    #[test]
    fn test_ws_subscription_serialize() {
        let sub = WsSubscription {
            action: WsAction::Subscribe,
            channel: "api_account".to_string(),
            key: Some("USD".to_string()),
            api_key: "test_key".to_string(),
            timestamp: "1714967864706".to_string(),
            signature: "abc123".to_string(),
        };

        let json = serde_json::to_string(&sub).unwrap();
        assert!(json.contains("\"action\":\"SUBSCRIBE\""));
        assert!(json.contains("\"channel\":\"api_account\""));
    }
}
