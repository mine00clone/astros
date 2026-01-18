//! Balance-related types and structures.

use crate::primitives::{LogId, Symbol};
use crate::serde_helpers::{deserialize_decimal, serialize_decimal};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Balance query request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceRequest {
    pub symbol: Symbol,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
}

/// Balance query response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceResponse {
    /// Total balance (available + frozen)
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub amount: Decimal,

    /// Available balance (can be used for trading)
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub available_amount: Decimal,

    /// Frozen balance (locked in orders or positions)
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub frozen_amount: Decimal,

    /// Log ID for deduplication and ordering
    /// IMPORTANT: Use this to ensure updates are applied in order
    pub log_id: LogId,

    /// Currency symbol
    pub symbol: Symbol,
}

impl BalanceResponse {
    /// Get total balance (available + frozen)
    pub fn total(&self) -> Decimal {
        self.available_amount + self.frozen_amount
    }

    /// Check if this balance update is newer than another
    pub fn is_newer_than(&self, other: &Self) -> bool {
        self.log_id > other.log_id
    }
}

/// Balance view for application use
#[derive(Debug, Clone)]
pub struct BalanceView {
    pub symbol: Symbol,
    pub available: Decimal,
    pub frozen: Decimal,
    pub total: Decimal,
    pub log_id: LogId,
    pub updated_at_ms: i64,
}

impl BalanceView {
    pub fn from_response(response: BalanceResponse, updated_at_ms: i64) -> Self {
        Self {
            total: response.total(),
            available: response.available_amount,
            frozen: response.frozen_amount,
            log_id: response.log_id,
            symbol: response.symbol,
            updated_at_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_balance_response_deserialize() {
        let json = r#"{
            "amount": "10000.50",
            "availableAmount": "8000.25",
            "frozenAmount": "2000.25",
            "logId": 12345,
            "symbol": "USD"
        }"#;

        let balance: BalanceResponse = serde_json::from_str(json).unwrap();
        assert_eq!(balance.amount, Decimal::from_str("10000.50").unwrap());
        assert_eq!(balance.available_amount, Decimal::from_str("8000.25").unwrap());
        assert_eq!(balance.frozen_amount, Decimal::from_str("2000.25").unwrap());
        assert_eq!(balance.log_id.as_i64(), 12345);
        assert_eq!(balance.symbol.as_str(), "USD");
        assert_eq!(balance.total(), Decimal::from_str("10000.50").unwrap());
    }

    #[test]
    fn test_balance_ordering() {
        let balance1 = BalanceResponse {
            amount: Decimal::from(1000),
            available_amount: Decimal::from(800),
            frozen_amount: Decimal::from(200),
            log_id: LogId::new(100),
            symbol: Symbol::from("USD"),
        };

        let balance2 = BalanceResponse {
            amount: Decimal::from(1000),
            available_amount: Decimal::from(800),
            frozen_amount: Decimal::from(200),
            log_id: LogId::new(101),
            symbol: Symbol::from("USD"),
        };

        assert!(balance2.is_newer_than(&balance1));
        assert!(!balance1.is_newer_than(&balance2));
    }
}
