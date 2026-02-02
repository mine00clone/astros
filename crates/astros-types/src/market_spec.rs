//! Market specification snapshot types.

use crate::primitives::PairName;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MarketSpec {
    pub pair: PairName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_tick: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qty_step: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_qty: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_qty: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_market: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_limit: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_post_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_decimals: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qty_decimals: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<serde_json::Value>,
}
