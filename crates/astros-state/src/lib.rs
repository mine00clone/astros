//! In-memory state management using DashMap for concurrent access
//!
//! Maintains:
//! - Account balances (by symbol)
//! - Open orders (by order ID and client order ID)
//! - Positions (by pair)
//! - Last fill/order IDs (for backfill cursors)

use astros_error::{AstrosError, Result};
use astros_types::*;
use dashmap::DashMap;
use std::sync::Arc;

/// Thread-safe in-memory state
#[derive(Clone)]
pub struct AstrosState {
    /// Account balances by symbol
    balances: Arc<DashMap<Symbol, BalanceResponse>>,

    /// Open orders by order ID
    orders_by_id: Arc<DashMap<OrderId, OrderView>>,

    /// Open orders by client order ID
    orders_by_client_id: Arc<DashMap<ClientOrderId, OrderId>>,

    /// Positions by pair (keyed by pair_name + direction for long/short separately)
    positions: Arc<DashMap<String, PositionEvent>>,

    /// Last fill ID seen (for backfill cursor)
    last_fill_id: Arc<DashMap<PairName, i64>>,

    /// Last order ID seen (for backfill cursor)
    last_order_id: Arc<DashMap<PairName, i64>>,
}

impl Default for AstrosState {
    fn default() -> Self {
        Self::new()
    }
}

impl AstrosState {
    pub fn new() -> Self {
        Self {
            balances: Arc::new(DashMap::new()),
            orders_by_id: Arc::new(DashMap::new()),
            orders_by_client_id: Arc::new(DashMap::new()),
            positions: Arc::new(DashMap::new()),
            last_fill_id: Arc::new(DashMap::new()),
            last_order_id: Arc::new(DashMap::new()),
        }
    }

    // ========= Balance Operations =========

    pub fn update_balance(&self, symbol: Symbol, balance: BalanceResponse) -> Result<()> {
        if let Some(existing) = self.balances.get(&symbol) {
            if balance.log_id <= existing.log_id {
                return Err(AstrosError::InvalidRequest(format!(
                    "balance log_id out of order: new={} existing={}",
                    balance.log_id.as_i64(),
                    existing.log_id.as_i64()
                )));
            }
        }
        self.balances.insert(symbol, balance);
        Ok(())
    }

    pub fn get_balance(&self, symbol: &Symbol) -> Option<BalanceResponse> {
        self.balances.get(symbol).map(|b| b.clone())
    }

    pub fn list_balances(&self) -> Vec<(Symbol, BalanceResponse)> {
        self.balances
            .iter()
            .map(|entry| (entry.key().clone(), entry.value().clone()))
            .collect()
    }

    // ========= Order Operations =========

    pub fn add_order(&self, order: OrderView) {
        let order_id = order.order_id;
        let client_id = order.client_order_id.clone();

        self.orders_by_id.insert(order_id, order);
        self.orders_by_client_id.insert(client_id, order_id);
    }

    pub fn remove_order(&self, order_id: OrderId) -> Option<OrderView> {
        if let Some((_, order)) = self.orders_by_id.remove(&order_id) {
            self.orders_by_client_id.remove(&order.client_order_id);
            Some(order)
        } else {
            None
        }
    }

    pub fn remove_order_by_client_id(&self, client_id: &ClientOrderId) -> Option<OrderView> {
        if let Some((_, order_id)) = self.orders_by_client_id.remove(client_id) {
            self.orders_by_id.remove(&order_id).map(|(_, o)| o)
        } else {
            None
        }
    }

    pub fn get_order(&self, order_id: &OrderId) -> Option<OrderView> {
        self.orders_by_id.get(order_id).map(|o| o.clone())
    }

    pub fn get_order_by_client_id(&self, client_id: &ClientOrderId) -> Option<OrderView> {
        self.orders_by_client_id
            .get(client_id)
            .and_then(|order_id| self.orders_by_id.get(&order_id))
            .map(|o| o.clone())
    }

    pub fn list_orders(&self) -> Vec<OrderView> {
        self.orders_by_id
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn list_orders_by_pair(&self, pair: &PairName) -> Vec<OrderView> {
        self.orders_by_id
            .iter()
            .filter(|entry| &entry.value().pair == pair)
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn count_orders(&self) -> usize {
        self.orders_by_id.len()
    }

    // ========= Position Operations =========

    fn position_key(pair: &PairName, direction: Direction) -> String {
        format!("{}:{}", pair.as_str(), direction.is_long())
    }

    pub fn update_position(&self, position: PositionEvent) {
        let key = Self::position_key(&position.pair_name, position.direction);
        self.positions.insert(key, position);
    }

    pub fn remove_position(&self, pair: &PairName, direction: Direction) -> Option<PositionEvent> {
        let key = Self::position_key(pair, direction);
        self.positions.remove(&key).map(|(_, p)| p)
    }

    pub fn get_position(&self, pair: &PairName, direction: Direction) -> Option<PositionEvent> {
        let key = Self::position_key(pair, direction);
        self.positions.get(&key).map(|p| p.clone())
    }

    pub fn list_positions(&self) -> Vec<PositionEvent> {
        self.positions
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn list_positions_by_pair(&self, pair: &PairName) -> Vec<PositionEvent> {
        self.positions
            .iter()
            .filter(|entry| &entry.value().pair_name == pair)
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn count_positions(&self) -> usize {
        self.positions.len()
    }

    // ========= Cursor Operations (for backfill) =========

    pub fn update_last_fill_id(&self, pair: PairName, fill_id: i64) {
        self.last_fill_id
            .entry(pair)
            .and_modify(|id| {
                if fill_id > *id {
                    *id = fill_id;
                }
            })
            .or_insert(fill_id);
    }

    pub fn get_last_fill_id(&self, pair: &PairName) -> Option<i64> {
        self.last_fill_id.get(pair).map(|id| *id)
    }

    pub fn update_last_order_id(&self, pair: PairName, order_id: i64) {
        self.last_order_id
            .entry(pair)
            .and_modify(|id| {
                if order_id > *id {
                    *id = order_id;
                }
            })
            .or_insert(order_id);
    }

    pub fn get_last_order_id(&self, pair: &PairName) -> Option<i64> {
        self.last_order_id.get(pair).map(|id| *id)
    }

    // ========= Clear Operations =========

    pub fn clear_all_orders(&self) {
        self.orders_by_id.clear();
        self.orders_by_client_id.clear();
    }

    pub fn clear_all_positions(&self) {
        self.positions.clear();
    }

    pub fn clear_all(&self) {
        self.balances.clear();
        self.orders_by_id.clear();
        self.orders_by_client_id.clear();
        self.positions.clear();
        self.last_fill_id.clear();
        self.last_order_id.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn test_balance_operations() {
        let state = AstrosState::new();
        let symbol = Symbol::new("USDT".to_string());
        let balance = BalanceResponse {
            amount: Decimal::from(1100),
            available_amount: Decimal::from(1000),
            frozen_amount: Decimal::from(100),
            log_id: LogId::new(1),
            symbol: symbol.clone(),
        };

        state.update_balance(symbol.clone(), balance.clone()).unwrap();
        let retrieved = state.get_balance(&symbol).unwrap();
        assert_eq!(retrieved.amount, Decimal::from(1100));

        let balances = state.list_balances();
        assert_eq!(balances.len(), 1);
    }

    #[test]
    fn test_balance_log_id_ordering() {
        let state = AstrosState::new();
        let symbol = Symbol::new("USDT".to_string());
        let first = BalanceResponse {
            amount: Decimal::from(1100),
            available_amount: Decimal::from(1000),
            frozen_amount: Decimal::from(100),
            log_id: LogId::new(10),
            symbol: symbol.clone(),
        };
        let second = BalanceResponse {
            amount: Decimal::from(1200),
            available_amount: Decimal::from(1100),
            frozen_amount: Decimal::from(100),
            log_id: LogId::new(9),
            symbol: symbol.clone(),
        };

        state.update_balance(symbol.clone(), first).unwrap();
        let err = state.update_balance(symbol, second).unwrap_err();
        assert!(err.to_string().contains("log_id out of order"));
    }

    #[test]
    fn test_order_operations() {
        let state = AstrosState::new();
        let order = OrderView {
            order_id: OrderId::new(12345),
            client_order_id: ClientOrderId::new("test-order-1".to_string()),
            pair: PairName::new("BTC-USDT".to_string()),
            price: Decimal::from(50000),
            quantity: Decimal::from(1),
            filled_quantity: Decimal::ZERO,
            direction: Direction::Long,
            is_close: false,
            is_market: false,
            position_type: PositionType::OneWayCross,
            match_type: MatchType::Gtc,
            status: OrderStatus::Active,
            created_at_ms: 1234567890,
            updated_at_ms: 1234567890,
        };

        state.add_order(order.clone());
        assert_eq!(state.count_orders(), 1);

        let retrieved = state.get_order(&order.order_id).unwrap();
        assert_eq!(retrieved.order_id, order.order_id);

        let retrieved_by_client = state.get_order_by_client_id(&order.client_order_id).unwrap();
        assert_eq!(retrieved_by_client.order_id, order.order_id);

        let removed = state.remove_order(order.order_id).unwrap();
        assert_eq!(removed.order_id, order.order_id);
        assert_eq!(state.count_orders(), 0);
    }

    #[test]
    fn test_position_operations() {
        let state = AstrosState::new();
        let pair = PairName::new("BTC-USDT".to_string());
        let position = PositionEvent {
            pair_name: pair.clone(),
            direction: Direction::Long,
            quantity: Decimal::from(1),
            entry_price: Decimal::from(50000),
            unrealized_pnl: Decimal::from(1000),
            leverage: 10,
            update_time: 1234567890,
        };

        state.update_position(position.clone());

        let retrieved = state.get_position(&pair, Direction::Long).unwrap();
        assert_eq!(retrieved.pair_name, pair);
        assert_eq!(state.count_positions(), 1);

        let removed = state.remove_position(&pair, Direction::Long).unwrap();
        assert_eq!(removed.pair_name, pair);
        assert_eq!(state.count_positions(), 0);
    }

    #[test]
    fn test_cursor_operations() {
        let state = AstrosState::new();
        let pair = PairName::new("BTC-USDT".to_string());

        state.update_last_fill_id(pair.clone(), 100);
        assert_eq!(state.get_last_fill_id(&pair), Some(100));

        state.update_last_fill_id(pair.clone(), 50); // Should not update (older)
        assert_eq!(state.get_last_fill_id(&pair), Some(100));

        state.update_last_fill_id(pair.clone(), 150); // Should update (newer)
        assert_eq!(state.get_last_fill_id(&pair), Some(150));

        state.update_last_order_id(pair.clone(), 200);
        assert_eq!(state.get_last_order_id(&pair), Some(200));
    }

    #[test]
    fn test_clear_operations() {
        let state = AstrosState::new();
        let pair = PairName::new("BTC-USDT".to_string());
        let order = OrderView {
            order_id: OrderId::new(12345),
            client_order_id: ClientOrderId::new("test-order-1".to_string()),
            pair: pair.clone(),
            price: Decimal::from(50000),
            quantity: Decimal::from(1),
            filled_quantity: Decimal::ZERO,
            direction: Direction::Long,
            is_close: false,
            is_market: false,
            position_type: PositionType::OneWayCross,
            match_type: MatchType::Gtc,
            status: OrderStatus::Active,
            created_at_ms: 1234567890,
            updated_at_ms: 1234567890,
        };

        state.add_order(order);
        state.clear_all_orders();
        assert_eq!(state.count_orders(), 0);

        state.clear_all();
        assert_eq!(state.list_balances().len(), 0);
    }

    #[test]
    fn test_position_direction_separation() {
        let state = AstrosState::new();
        let pair = PairName::new("BTC-USDT".to_string());

        let long_position = PositionEvent {
            pair_name: pair.clone(),
            direction: Direction::Long,
            quantity: Decimal::from(1),
            entry_price: Decimal::from(50000),
            unrealized_pnl: Decimal::from(1000),
            leverage: 10,
            update_time: 1234567890,
        };

        let short_position = PositionEvent {
            pair_name: pair.clone(),
            direction: Direction::Short,
            quantity: Decimal::from(2),
            entry_price: Decimal::from(51000),
            unrealized_pnl: Decimal::from(-500),
            leverage: 10,
            update_time: 1234567891,
        };

        state.update_position(long_position);
        state.update_position(short_position);

        assert_eq!(state.count_positions(), 2);

        let long = state.get_position(&pair, Direction::Long).unwrap();
        assert_eq!(long.quantity, Decimal::from(1));

        let short = state.get_position(&pair, Direction::Short).unwrap();
        assert_eq!(short.quantity, Decimal::from(2));

        state.remove_position(&pair, Direction::Long);
        assert_eq!(state.count_positions(), 1);

        let remaining = state.get_position(&pair, Direction::Short).unwrap();
        assert_eq!(remaining.quantity, Decimal::from(2));
    }
}
