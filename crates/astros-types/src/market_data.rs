//! Market data types (public REST endpoints).

use crate::serde_helpers::{deserialize_decimal, serialize_decimal};
use crate::primitives::PairName;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IndexPriceResponse(
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub Decimal,
);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MarkPriceResponse(
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub Decimal,
);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticker24hResponse {
    pub contract_pair_id: i64,
    pub period: String,
    pub time: i64,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub open: Decimal,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub close: Decimal,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub low: Decimal,
    #[serde(
        rename = "hight",
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub high: Decimal,
    pub count: i64,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub quantity: Decimal,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeItem {
    pub contract_match_pair_id: i64,
    pub contract_pair_id: i64,
    pub pair: Option<PairName>,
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
    pub amount: Decimal,
    pub is_long: bool,
    pub time: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DepthLevel {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepthResponse {
    pub bids: Vec<DepthLevel>,
    pub asks: Vec<DepthLevel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KlineItem {
    pub contract_pair_id: i64,
    pub period: String,
    pub time: i64,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub open: Decimal,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub close: Decimal,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub low: Decimal,
    #[serde(
        rename = "hight",
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub high: Decimal,
    pub count: i64,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub quantity: Decimal,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenInterestItem {
    pub contract_pair_id: i64,
    pub symbol: String,
    #[serde(
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub amount: Decimal,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FundingCurrent {
    pub symbol: String,
    #[serde(
        rename = "fundingRate",
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub funding_rate: Decimal,
    #[serde(rename = "nextSettlementTime")]
    pub next_settlement_time: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FundingHistoryItem {
    pub id: i64,
    pub symbol: String,
    #[serde(
        rename = "fundingRate",
        deserialize_with = "deserialize_decimal",
        serialize_with = "serialize_decimal"
    )]
    pub funding_rate: Decimal,
    pub funding_rate_time: String,
}
