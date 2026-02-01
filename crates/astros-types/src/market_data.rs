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

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn test_index_price_deserialize() {
        let json = r#""77081.9755""#;
        let value: IndexPriceResponse = serde_json::from_str(json).unwrap();
        assert_eq!(value.0, Decimal::from_str_exact("77081.9755").unwrap());
    }

    #[test]
    fn test_mark_price_deserialize() {
        let json = r#""77059.0528335555""#;
        let value: MarkPriceResponse = serde_json::from_str(json).unwrap();
        assert_eq!(
            value.0,
            Decimal::from_str_exact("77059.0528335555").unwrap()
        );
    }

    #[test]
    fn test_ticker_24h_deserialize() {
        let json = r#"{
            "contractPairId": 2,
            "period": "1DAY",
            "time": 0,
            "open": "77601.43",
            "close": "78774.37",
            "low": "75749.83",
            "hight": "80436.52",
            "count": 7557,
            "quantity": "79.1632",
            "amount": "6179772.676543"
        }"#;
        let value: Ticker24hResponse = serde_json::from_str(json).unwrap();
        assert_eq!(value.contract_pair_id, 2);
        assert_eq!(value.high, Decimal::from_str_exact("80436.52").unwrap());
    }

    #[test]
    fn test_depth_deserialize() {
        let json = r#"{
            "bids": [{"price": "77068.22", "quantity": "1.2952"}],
            "asks": [{"price": "77074.39", "quantity": "1.2958"}]
        }"#;
        let value: DepthResponse = serde_json::from_str(json).unwrap();
        assert_eq!(value.bids.len(), 1);
        assert_eq!(value.asks.len(), 1);
    }

    #[test]
    fn test_kline_deserialize() {
        let json = r#"{
            "contractPairId": 2,
            "period": "1HOUR",
            "time": 1769961600000,
            "open": "77601.43",
            "close": "77052",
            "low": "77052",
            "hight": "77519.65",
            "count": 30,
            "quantity": "0.31",
            "amount": "23951.211257"
        }"#;
        let value: KlineItem = serde_json::from_str(json).unwrap();
        assert_eq!(value.contract_pair_id, 2);
        assert_eq!(value.high, Decimal::from_str_exact("77519.65").unwrap());
    }

    #[test]
    fn test_oi_deserialize() {
        let json = r#"{
            "contractPairId": 2,
            "symbol": "BTC-USD",
            "amount": "2762435.7565413129349",
            "count": 966
        }"#;
        let value: OpenInterestItem = serde_json::from_str(json).unwrap();
        assert_eq!(value.symbol, "BTC-USD");
        assert_eq!(
            value.amount,
            Decimal::from_str_exact("2762435.7565413129349").unwrap()
        );
    }

    #[test]
    fn test_funding_current_deserialize() {
        let json = r#"{
            "symbol": "BTC-USD",
            "fundingRate": "0.0000125",
            "nextSettlementTime": 1769965200000
        }"#;
        let value: FundingCurrent = serde_json::from_str(json).unwrap();
        assert_eq!(value.symbol, "BTC-USD");
        assert_eq!(
            value.funding_rate,
            Decimal::from_str_exact("0.0000125").unwrap()
        );
    }

    #[test]
    fn test_funding_history_deserialize() {
        let json = r#"{
            "id": 14131,
            "symbol": "BTC-USD",
            "fundingRate": "-0.000006",
            "fundingRateTime": "20260201160000"
        }"#;
        let value: FundingHistoryItem = serde_json::from_str(json).unwrap();
        assert_eq!(value.id, 14131);
        assert_eq!(value.symbol, "BTC-USD");
    }
}
