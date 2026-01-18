//! Trade/fill history related types.

use crate::primitives::{ClientOrderId, OrderId, PairName, Symbol, TradeId};
use crate::serde_helpers::{deserialize_decimal, deserialize_decimal_option, serialize_decimal};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Fill history request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FillHistoryRequest {
    /// Trading pair (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_name: Option<PairName>,

    /// Currency symbol (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<Symbol>,

    /// Start time (milliseconds, max 7 days range)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,

    /// End time (milliseconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,

    /// Query by ID less than or equal to this (for pagination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_le: Option<i64>,

    /// Page size (max 500)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Fill history response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FillHistoryResponse {
    pub fills: Vec<Fill>,
}

/// Individual fill/trade
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fill {
    /// Fill/trade ID
    pub id: TradeId,

    /// Order ID
    pub entrust_id: OrderId,

    /// Client order ID
    pub client_order_id: ClientOrderId,

    /// Trading pair
    pub pair_name: PairName,

    /// Fill price
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub price: Decimal,

    /// Fill quantity
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub quantity: Decimal,

    /// Fee currency
    pub fee_currency: Symbol,

    /// Fee amount
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub fee: Decimal,

    /// Realized PnL (if closing position)
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_decimal_option",
        default
    )]
    pub realized_pnl: Option<Decimal>,

    /// Trade time (milliseconds)
    pub trade_time: i64,

    /// true = LONG, false = SHORT
    pub is_long: bool,

    /// true = close position, false = open position
    pub is_close: bool,
}

/// Order history request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderHistoryRequest {
    /// Trading pair (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_name: Option<PairName>,

    /// Currency symbol (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<Symbol>,

    /// Start time (milliseconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,

    /// End time (milliseconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,

    /// Query by ID less than or equal to this (for pagination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_le: Option<i64>,

    /// Page size
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,

    /// Sort order: 1 = ascending, -1 = descending
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Order history response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderHistoryResponse {
    pub orders: Vec<HistoricalOrder>,
}

/// Historical order record
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoricalOrder {
    pub id: i64,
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

    /// 0=new, 1=active, 2=filled, 3=canceled, 4=expired, 5=partially filled
    pub status: i32,

    pub is_long: bool,
    pub is_close: bool,
    pub is_market: bool,

    pub create_time: i64,
    pub update_time: i64,
}

/// Trade view for application use
#[derive(Debug, Clone)]
pub struct TradeView {
    pub trade_id: TradeId,
    pub order_id: OrderId,
    pub client_order_id: ClientOrderId,
    pub pair: PairName,
    pub price: Decimal,
    pub quantity: Decimal,
    pub fee_currency: Symbol,
    pub fee: Decimal,
    pub realized_pnl: Option<Decimal>,
    pub is_long: bool,
    pub is_close: bool,
    pub trade_time_ms: i64,
}

impl TradeView {
    pub fn from_fill(fill: Fill) -> Self {
        Self {
            trade_id: fill.id,
            order_id: fill.entrust_id,
            client_order_id: fill.client_order_id,
            pair: fill.pair_name,
            price: fill.price,
            quantity: fill.quantity,
            fee_currency: fill.fee_currency,
            fee: fill.fee,
            realized_pnl: fill.realized_pnl,
            is_long: fill.is_long,
            is_close: fill.is_close,
            trade_time_ms: fill.trade_time,
        }
    }

    pub fn notional_value(&self) -> Decimal {
        self.price * self.quantity
    }

    pub fn net_pnl(&self) -> Option<Decimal> {
        self.realized_pnl.map(|pnl| pnl - self.fee)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_fill_deserialize() {
        let json = r#"{
            "id": 123456,
            "entrustId": 789,
            "clientOrderId": "test-1",
            "pairName": "ETH-USD",
            "price": "3500.00",
            "quantity": "0.1",
            "feeCurrency": "USD",
            "fee": "0.35",
            "realizedPnl": "10.50",
            "tradeTime": 1714967864706,
            "isLong": true,
            "isClose": false
        }"#;

        let fill: Fill = serde_json::from_str(json).unwrap();
        assert_eq!(fill.id.as_i64(), 123456);
        assert_eq!(fill.price, Decimal::from_str("3500.00").unwrap());
        assert_eq!(fill.quantity, Decimal::from_str("0.1").unwrap());
        assert_eq!(fill.fee, Decimal::from_str("0.35").unwrap());
        assert_eq!(fill.realized_pnl, Some(Decimal::from_str("10.50").unwrap()));
    }

    #[test]
    fn test_trade_view_calculations() {
        let fill = Fill {
            id: TradeId::new(123),
            entrust_id: OrderId::new(456),
            client_order_id: ClientOrderId::from("test-1"),
            pair_name: PairName::from("ETH-USD"),
            price: Decimal::from_str("3500").unwrap(),
            quantity: Decimal::from_str("0.1").unwrap(),
            fee_currency: Symbol::from("USD"),
            fee: Decimal::from_str("0.35").unwrap(),
            realized_pnl: Some(Decimal::from_str("10.50").unwrap()),
            trade_time: 1000000,
            is_long: true,
            is_close: false,
        };

        let view = TradeView::from_fill(fill);
        assert_eq!(view.notional_value(), Decimal::from_str("350").unwrap());
        assert_eq!(view.net_pnl(), Some(Decimal::from_str("10.15").unwrap()));
    }
}
