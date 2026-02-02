//! Normalize intent into an exchange-ready order.

use crate::idempotency::IdempotencyKeyGen;
use crate::types::{ExecutorConfig, NormalizedOrder};
use astros_error::{AstrosError, Result};
use astros_types::{
    Direction, Intent, MarketSpec, MatchType, OrderKind, PriceSpec, QtySpec,
};
use rust_decimal::Decimal;

pub fn normalize_intent(
    intent: &Intent,
    market_spec: &MarketSpec,
    _config: &ExecutorConfig,
    ids: &IdempotencyKeyGen,
) -> Result<NormalizedOrder> {
    match intent.order_kind {
        OrderKind::Market => match market_spec.allow_market {
            Some(true) => {}
            Some(false) => {
                return Err(AstrosError::InvalidRequest("market orders not allowed".to_string()));
            }
            None => {
                return Err(AstrosError::InvalidRequest(
                    "MarketSpec missing allow_market".to_string(),
                ));
            }
        },
        OrderKind::Limit => match market_spec.allow_limit {
            Some(true) => {}
            Some(false) => {
                return Err(AstrosError::InvalidRequest("limit orders not allowed".to_string()));
            }
            None => {
                return Err(AstrosError::InvalidRequest(
                    "MarketSpec missing allow_limit".to_string(),
                ));
            }
        },
    }

    let price_tick = market_spec.price_tick.ok_or_else(|| {
        AstrosError::InvalidRequest("MarketSpec missing price_tick".to_string())
    })?;
    let qty_step = market_spec.qty_step.ok_or_else(|| {
        AstrosError::InvalidRequest("MarketSpec missing qty_step".to_string())
    })?;

    let raw_price = match (&intent.order_kind, &intent.price_spec) {
        (OrderKind::Market, _) => Decimal::ZERO,
        (OrderKind::Limit, PriceSpec::Limit(price)) => *price,
        (OrderKind::Limit, PriceSpec::Offset(_)) => {
            return Err(AstrosError::InvalidRequest(
                "offset price requires market data".to_string(),
            ))
        }
        (OrderKind::Limit, PriceSpec::Market) => {
            return Err(AstrosError::InvalidRequest(
                "limit order requires explicit price".to_string(),
            ))
        }
    };

    let price = if intent.order_kind == OrderKind::Market {
        raw_price
    } else {
        snap_to_step(raw_price, price_tick)
    };

    let raw_qty = match &intent.qty_spec {
        QtySpec::Quantity(q) => *q,
        QtySpec::Notional(amount) => {
            if price.is_zero() {
                return Err(AstrosError::InvalidRequest(
                    "notional quantity requires price".to_string(),
                ));
            }
            *amount / price
        }
    };

    let quantity = snap_to_step(raw_qty, qty_step);
    if quantity <= Decimal::ZERO {
        return Err(AstrosError::InvalidRequest(
            "quantity must be greater than zero".to_string(),
        ));
    }

    if let Some(min_qty) = market_spec.min_qty {
        if quantity < min_qty {
            return Err(AstrosError::InvalidRequest("quantity below min".to_string()));
        }
    }

    if let Some(max_qty) = market_spec.max_qty {
        if quantity > max_qty {
            return Err(AstrosError::InvalidRequest("quantity above max".to_string()));
        }
    }

    if market_spec.min_amount.is_some() || market_spec.max_amount.is_some() {
        if price.is_zero() {
            return Err(AstrosError::InvalidRequest(
                "amount checks require price".to_string(),
            ));
        }
        let notional = price * quantity;
        if let Some(min_amount) = market_spec.min_amount {
            if notional < min_amount {
                return Err(AstrosError::InvalidRequest(
                    "amount below min".to_string(),
                ));
            }
        }
        if let Some(max_amount) = market_spec.max_amount {
            if notional > max_amount {
                return Err(AstrosError::InvalidRequest(
                    "amount above max".to_string(),
                ));
            }
        }
    }

    let match_type = if intent.post_only.unwrap_or(false) {
        if market_spec.allow_post_only == Some(false) {
            return Err(AstrosError::InvalidRequest(
                "post-only not allowed".to_string(),
            ));
        }
        if market_spec.allow_post_only.is_none() {
            return Err(AstrosError::InvalidRequest(
                "MarketSpec missing allow_post_only".to_string(),
            ));
        }
        MatchType::PostOnly
    } else {
        intent.tif.ok_or_else(|| {
            AstrosError::InvalidRequest(
                "tif (match type) must be set explicitly when post_only is false".to_string(),
            )
        })?
    };

    let position_type = intent.position_type.ok_or_else(|| {
        AstrosError::InvalidRequest("position_type must be set explicitly".to_string())
    })?;
    let leverage = intent
        .leverage
        .ok_or_else(|| AstrosError::InvalidRequest("leverage must be set explicitly".to_string()))?;

    let is_long = matches!(intent.direction, Direction::Long);
    let client_order_id = intent
        .client_order_id
        .clone()
        .unwrap_or_else(|| ids.next_client_order_id());

    Ok(NormalizedOrder {
        pair: intent.pair.clone(),
        price,
        quantity,
        lever: leverage,
        is_long,
        is_market: matches!(intent.order_kind, OrderKind::Market),
        position_type,
        match_type,
        client_order_id,
        is_close: intent.is_close,
        trigger_type: None,
        trigger_price: None,
    })
}

fn snap_to_step(value: Decimal, step: Decimal) -> Decimal {
    if step.is_zero() {
        return value;
    }
    let steps = (value / step).floor();
    steps * step
}

#[cfg(test)]
mod tests {
    use super::*;
    use astros_types::{Intent, MatchType, OrderKind, PairName, PositionType};
    use std::str::FromStr;

    fn base_intent() -> Intent {
        Intent {
            intent_id: astros_types::IntentId::new("intent-1"),
            plan_id: None,
            pair: PairName::from("BTC-USD"),
            direction: Direction::Long,
            order_kind: OrderKind::Limit,
            price_spec: PriceSpec::Limit(Decimal::from_str("100").unwrap()),
            qty_spec: QtySpec::Quantity(Decimal::from_str("1").unwrap()),
            tif: Some(MatchType::Gtc),
            post_only: None,
            position_type: Some(PositionType::OneWayIsolated),
            leverage: Some(1),
            is_close: None,
            client_order_id: None,
            cancel_after_ms: None,
            tags: Vec::new(),
            created_at_ms: 0,
        }
    }

    fn base_spec() -> MarketSpec {
        MarketSpec {
            pair: PairName::from("BTC-USD"),
            price_tick: Some(Decimal::from_str("0.1").unwrap()),
            qty_step: Some(Decimal::from_str("0.1").unwrap()),
            min_qty: Some(Decimal::from_str("0.1").unwrap()),
            max_qty: Some(Decimal::from_str("10").unwrap()),
            min_amount: None,
            max_amount: None,
            allow_market: Some(true),
            allow_limit: Some(true),
            allow_post_only: Some(true),
            price_decimals: None,
            qty_decimals: None,
            source: None,
            updated_at_ms: None,
            raw: None,
        }
    }

    fn base_config() -> ExecutorConfig {
        ExecutorConfig {
            confirm_timeout_ms: 1000,
            fallback_poll_interval_ms: 100,
            fallback_enabled: false,
            default_leverage: 1,
            default_position_type: PositionType::OneWayIsolated,
            default_match_type: MatchType::Gtc,
            client_order_id_prefix: "test".to_string(),
        }
    }

    #[test]
    fn rejects_missing_allow_market() {
        let mut intent = base_intent();
        intent.order_kind = OrderKind::Market;
        let mut spec = base_spec();
        spec.allow_market = None;
        let ids = IdempotencyKeyGen::new("test");
        let err = normalize_intent(&intent, &spec, &base_config(), &ids).unwrap_err();
        assert!(err.to_string().contains("allow_market"));
    }

    #[test]
    fn rejects_zero_quantity_after_rounding() {
        let mut intent = base_intent();
        intent.qty_spec = QtySpec::Quantity(Decimal::from_str("0.01").unwrap());
        let spec = base_spec();
        let ids = IdempotencyKeyGen::new("test");
        let err = normalize_intent(&intent, &spec, &base_config(), &ids).unwrap_err();
        assert!(err.to_string().contains("quantity must be greater than zero"));
    }

    #[test]
    fn rejects_missing_tif_when_not_post_only() {
        let mut intent = base_intent();
        intent.tif = None;
        intent.post_only = Some(false);
        let spec = base_spec();
        let ids = IdempotencyKeyGen::new("test");
        let err = normalize_intent(&intent, &spec, &base_config(), &ids).unwrap_err();
        assert!(err.to_string().contains("tif"));
    }

    #[test]
    fn rejects_missing_leverage() {
        let mut intent = base_intent();
        intent.leverage = None;
        let spec = base_spec();
        let ids = IdempotencyKeyGen::new("test");
        let err = normalize_intent(&intent, &spec, &base_config(), &ids).unwrap_err();
        assert!(err.to_string().contains("leverage"));
    }

    #[test]
    fn rejects_missing_position_type() {
        let mut intent = base_intent();
        intent.position_type = None;
        let spec = base_spec();
        let ids = IdempotencyKeyGen::new("test");
        let err = normalize_intent(&intent, &spec, &base_config(), &ids).unwrap_err();
        assert!(err.to_string().contains("position_type"));
    }

    #[test]
    fn enforces_min_amount() {
        let mut spec = base_spec();
        spec.min_amount = Some(Decimal::from_str("200").unwrap());
        let intent = base_intent();
        let ids = IdempotencyKeyGen::new("test");
        let err = normalize_intent(&intent, &spec, &base_config(), &ids).unwrap_err();
        assert!(err.to_string().contains("amount below min"));
    }
}
