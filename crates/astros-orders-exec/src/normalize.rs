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
    config: &ExecutorConfig,
    ids: &IdempotencyKeyGen,
) -> Result<NormalizedOrder> {
    let allow_market = market_spec.allow_market.unwrap_or(true);
    let allow_limit = market_spec.allow_limit.unwrap_or(true);

    match intent.order_kind {
        OrderKind::Market if !allow_market => {
            return Err(AstrosError::InvalidRequest("market orders not allowed".to_string()));
        }
        OrderKind::Limit if !allow_limit => {
            return Err(AstrosError::InvalidRequest("limit orders not allowed".to_string()));
        }
        _ => {}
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

    let match_type = if intent.post_only.unwrap_or(false) {
        if market_spec.allow_post_only == Some(false) {
            return Err(AstrosError::InvalidRequest(
                "post-only not allowed".to_string(),
            ));
        }
        MatchType::PostOnly
    } else {
        intent.tif.unwrap_or(config.default_match_type)
    };

    let position_type = intent.position_type.unwrap_or(config.default_position_type);
    let leverage = intent.leverage.unwrap_or(config.default_leverage);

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
