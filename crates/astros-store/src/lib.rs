//! SQLite-based persistent storage for Astros data
//!
//! Stores:
//! - Raw JSON events (audit trail)
//! - Balances (normalized)
//! - Orders (normalized)
//! - Positions (normalized)
//! - Fills (normalized)

use astros_error::{AstrosError, Result};
use astros_types::*;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use sqlx::Row;
use std::str::FromStr;

pub struct AstrosStore {
    pool: SqlitePool,
}

impl AstrosStore {
    /// Create or open a database at the given path
    pub async fn new(db_path: &str) -> Result<Self> {
        let options = SqliteConnectOptions::from_str(db_path)
            .map_err(|e| AstrosError::Database(e.to_string()))?
            .create_if_missing(true);

        let pool = SqlitePool::connect_with(options)
            .await
            .map_err(|e| AstrosError::Database(e.to_string()))?;

        let store = Self { pool };
        store.init_schema().await?;
        Ok(store)
    }

    /// Initialize database schema
    async fn init_schema(&self) -> Result<()> {
        // Raw events table (audit trail)
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp_ms INTEGER NOT NULL,
                event_type TEXT NOT NULL,
                data_json TEXT NOT NULL,
                created_at INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Intent table (strategy output)
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS intents (
                intent_id TEXT PRIMARY KEY,
                plan_id TEXT,
                pair TEXT NOT NULL,
                data_json TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Execution table (executor output)
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS executions (
                execution_id TEXT PRIMARY KEY,
                intent_id TEXT NOT NULL,
                plan_id TEXT,
                status TEXT NOT NULL,
                data_json TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_executions_intent_id
            ON executions(intent_id)
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Balances table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS balances (
                symbol TEXT PRIMARY KEY,
                amount TEXT NOT NULL,
                available_amount TEXT NOT NULL,
                frozen_amount TEXT NOT NULL,
                log_id INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Orders table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS orders (
                order_id INTEGER PRIMARY KEY,
                client_order_id TEXT NOT NULL,
                pair TEXT NOT NULL,
                direction TEXT NOT NULL,
                is_close INTEGER NOT NULL,
                is_market INTEGER NOT NULL,
                match_type INTEGER NOT NULL,
                position_type INTEGER NOT NULL,
                price TEXT NOT NULL,
                quantity TEXT NOT NULL,
                filled_quantity TEXT NOT NULL,
                status INTEGER NOT NULL,
                created_at_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Create index on client_order_id
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_orders_client_order_id
            ON orders(client_order_id)
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Positions table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS positions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                pair TEXT NOT NULL,
                direction TEXT NOT NULL,
                quantity TEXT NOT NULL,
                entry_price TEXT NOT NULL,
                unrealized_pnl TEXT NOT NULL,
                leverage INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL,
                UNIQUE(pair, direction)
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        // Fills table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS fills (
                id INTEGER PRIMARY KEY,
                pair TEXT NOT NULL,
                order_id INTEGER NOT NULL,
                direction TEXT NOT NULL,
                price TEXT NOT NULL,
                quantity TEXT NOT NULL,
                fee TEXT NOT NULL,
                timestamp_ms INTEGER NOT NULL,
                created_at INTEGER NOT NULL DEFAULT (strftime('%s','now') * 1000)
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    // ========= Event Storage (Audit Trail) =========

    pub async fn store_event(&self, event_type: &str, data_json: &str, timestamp_ms: i64) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO events (timestamp_ms, event_type, data_json)
            VALUES (?, ?, ?)
            "#,
        )
        .bind(timestamp_ms)
        .bind(event_type)
        .bind(data_json)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    pub async fn get_events(&self, limit: i64) -> Result<Vec<(i64, String, String)>> {
        let rows = sqlx::query(
            r#"
            SELECT timestamp_ms, event_type, data_json
            FROM events
            ORDER BY id DESC
            LIMIT ?
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        let events = rows
            .iter()
            .map(|row| {
                (
                    row.get::<i64, _>(0),
                    row.get::<String, _>(1),
                    row.get::<String, _>(2),
                )
            })
            .collect();

        Ok(events)
    }

    // ========= Intent Storage =========

    pub async fn insert_intent(&self, intent: &Intent) -> Result<()> {
        let data_json =
            serde_json::to_string(intent).map_err(|e| AstrosError::Serialization(e.to_string()))?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO intents (intent_id, plan_id, pair, data_json, created_at_ms)
            VALUES (?, ?, ?, ?, ?)
            "#,
        )
        .bind(intent.intent_id.as_str())
        .bind(intent.plan_id.as_ref().map(|id| id.as_str()))
        .bind(intent.pair.as_str())
        .bind(data_json)
        .bind(intent.created_at_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    // ========= Execution Storage =========

    pub async fn insert_execution(&self, execution: &Execution) -> Result<()> {
        let data_json = serde_json::to_string(execution)
            .map_err(|e| AstrosError::Serialization(e.to_string()))?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO executions (
                execution_id, intent_id, plan_id, status, data_json, created_at_ms, updated_at_ms
            )
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(execution.execution_id.as_str())
        .bind(execution.intent_id.as_str())
        .bind(execution.plan_id.as_ref().map(|id| id.as_str()))
        .bind(execution.status.as_str())
        .bind(data_json)
        .bind(execution.timestamps.created_at_ms)
        .bind(execution.timestamps.finished_at_ms.unwrap_or(execution.timestamps.created_at_ms))
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    // ========= Balance Storage =========

    pub async fn upsert_balance(&self, balance: &BalanceResponse, updated_at_ms: i64) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO balances (symbol, amount, available_amount, frozen_amount, log_id, updated_at_ms)
            VALUES (?, ?, ?, ?, ?, ?)
            ON CONFLICT(symbol) DO UPDATE SET
                amount = excluded.amount,
                available_amount = excluded.available_amount,
                frozen_amount = excluded.frozen_amount,
                log_id = excluded.log_id,
                updated_at_ms = excluded.updated_at_ms
            "#,
        )
        .bind(balance.symbol.as_str())
        .bind(balance.amount.to_string())
        .bind(balance.available_amount.to_string())
        .bind(balance.frozen_amount.to_string())
        .bind(balance.log_id.as_i64())
        .bind(updated_at_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    pub async fn get_balance(&self, symbol: &str) -> Result<Option<BalanceResponse>> {
        let row = sqlx::query(
            r#"
            SELECT symbol, amount, available_amount, frozen_amount, log_id
            FROM balances
            WHERE symbol = ?
            "#,
        )
        .bind(symbol)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        if let Some(row) = row {
            let amount_str: String = row.get(1);
            let available_str: String = row.get(2);
            let frozen_str: String = row.get(3);

            Ok(Some(BalanceResponse {
                symbol: Symbol::new(row.get::<String, _>(0)),
                amount: amount_str
                    .parse()
                    .map_err(|e| AstrosError::Serialization(format!("Parse amount: {}", e)))?,
                available_amount: available_str
                    .parse()
                    .map_err(|e| AstrosError::Serialization(format!("Parse available: {}", e)))?,
                frozen_amount: frozen_str
                    .parse()
                    .map_err(|e| AstrosError::Serialization(format!("Parse frozen: {}", e)))?,
                log_id: LogId::new(row.get(4)),
            }))
        } else {
            Ok(None)
        }
    }

    // ========= Order Storage =========

    pub async fn upsert_order(&self, order: &OrderView) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO orders (
                order_id, client_order_id, pair, direction, is_close, is_market,
                match_type, position_type, price, quantity, filled_quantity,
                status, created_at_ms, updated_at_ms
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(order_id) DO UPDATE SET
                filled_quantity = excluded.filled_quantity,
                status = excluded.status,
                updated_at_ms = excluded.updated_at_ms
            "#,
        )
        .bind(order.order_id.as_i64())
        .bind(order.client_order_id.as_str())
        .bind(order.pair.as_str())
        .bind(if order.direction.is_long() { "long" } else { "short" })
        .bind(order.is_close as i64)
        .bind(order.is_market as i64)
        .bind(order.match_type as i64)
        .bind(order.position_type as i64)
        .bind(order.price.to_string())
        .bind(order.quantity.to_string())
        .bind(order.filled_quantity.to_string())
        .bind(order.status as i64)
        .bind(order.created_at_ms)
        .bind(order.updated_at_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    pub async fn delete_order(&self, order_id: i64) -> Result<()> {
        sqlx::query(
            r#"
            DELETE FROM orders WHERE order_id = ?
            "#,
        )
        .bind(order_id)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    // ========= Position Storage =========

    pub async fn upsert_position(&self, position: &PositionEvent, updated_at_ms: i64) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO positions (
                pair, direction, quantity, entry_price, unrealized_pnl, leverage, updated_at_ms
            )
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(pair, direction) DO UPDATE SET
                quantity = excluded.quantity,
                entry_price = excluded.entry_price,
                unrealized_pnl = excluded.unrealized_pnl,
                leverage = excluded.leverage,
                updated_at_ms = excluded.updated_at_ms
            "#,
        )
        .bind(position.pair_name.as_str())
        .bind(if position.direction.is_long() { "long" } else { "short" })
        .bind(position.quantity.to_string())
        .bind(position.entry_price.to_string())
        .bind(position.unrealized_pnl.to_string())
        .bind(position.leverage)
        .bind(updated_at_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    pub async fn delete_position(&self, pair: &str, direction: &str) -> Result<()> {
        sqlx::query(
            r#"
            DELETE FROM positions WHERE pair = ? AND direction = ?
            "#,
        )
        .bind(pair)
        .bind(direction)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    // ========= Fill Storage =========

    pub async fn insert_fill(
        &self,
        fill_id: i64,
        pair: &str,
        order_id: i64,
        direction: &str,
        price: &str,
        quantity: &str,
        fee: &str,
        timestamp_ms: i64,
    ) -> Result<()> {
        sqlx::query(
            r#"
            INSERT OR IGNORE INTO fills (id, pair, order_id, direction, price, quantity, fee, timestamp_ms)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(fill_id)
        .bind(pair)
        .bind(order_id)
        .bind(direction)
        .bind(price)
        .bind(quantity)
        .bind(fee)
        .bind(timestamp_ms)
        .execute(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(())
    }

    pub async fn get_max_fill_id(&self, pair: &str) -> Result<Option<i64>> {
        let row = sqlx::query(
            r#"
            SELECT MAX(id) FROM fills WHERE pair = ?
            "#,
        )
        .bind(pair)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AstrosError::Database(e.to_string()))?;

        Ok(row.and_then(|r| r.get(0)))
    }

    // ========= Utility =========

    pub async fn close(self) -> Result<()> {
        self.pool
            .close()
            .await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use tempfile::NamedTempFile;

    async fn create_test_store() -> (AstrosStore, NamedTempFile) {
        let temp_file = NamedTempFile::new().unwrap();
        let db_path = format!("sqlite://{}", temp_file.path().to_str().unwrap());
        let store = AstrosStore::new(&db_path).await.unwrap();
        (store, temp_file)
    }

    #[tokio::test]
    async fn test_event_storage() {
        let (store, _temp) = create_test_store().await;

        store
            .store_event("test_event", r#"{"key":"value"}"#, 1234567890)
            .await
            .unwrap();

        let events = store.get_events(10).await.unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].0, 1234567890);
        assert_eq!(events[0].1, "test_event");
    }

    #[tokio::test]
    async fn test_balance_storage() {
        let (store, _temp) = create_test_store().await;

        let balance = BalanceResponse {
            symbol: Symbol::new("USDT".to_string()),
            amount: Decimal::from(1100),
            available_amount: Decimal::from(1000),
            frozen_amount: Decimal::from(100),
            log_id: LogId::new(1),
        };

        store.upsert_balance(&balance, 1234567890).await.unwrap();

        let retrieved = store.get_balance("USDT").await.unwrap().unwrap();
        assert_eq!(retrieved.amount, Decimal::from(1100));
        assert_eq!(retrieved.available_amount, Decimal::from(1000));
    }

    #[tokio::test]
    async fn test_order_storage() {
        let (store, _temp) = create_test_store().await;

        let order = OrderView {
            order_id: OrderId::new(12345),
            client_order_id: ClientOrderId::new("test-1".to_string()),
            pair: PairName::new("BTC-USDT".to_string()),
            direction: Direction::Long,
            is_close: false,
            is_market: false,
            match_type: MatchType::Gtc,
            position_type: PositionType::OneWayCross,
            price: Decimal::from(50000),
            quantity: Decimal::from(1),
            filled_quantity: Decimal::ZERO,
            status: OrderStatus::Active,
            created_at_ms: 1234567890,
            updated_at_ms: 1234567890,
        };

        store.upsert_order(&order).await.unwrap();

        // Update the order
        let mut updated_order = order.clone();
        updated_order.filled_quantity = Decimal::from(1);
        updated_order.status = OrderStatus::Filled;

        store.upsert_order(&updated_order).await.unwrap();

        // Delete the order
        store.delete_order(12345).await.unwrap();
    }

    #[tokio::test]
    async fn test_position_storage() {
        let (store, _temp) = create_test_store().await;

        let position = PositionEvent {
            pair_name: PairName::new("BTC-USDT".to_string()),
            direction: Direction::Long,
            quantity: Decimal::from(1),
            entry_price: Decimal::from(50000),
            unrealized_pnl: Decimal::from(1000),
            leverage: 10,
            update_time: 1234567890,
        };

        store.upsert_position(&position, 1234567890).await.unwrap();
        store.delete_position("BTC-USDT", "long").await.unwrap();
    }

    #[tokio::test]
    async fn test_fill_storage() {
        let (store, _temp) = create_test_store().await;

        store
            .insert_fill(
                100,
                "BTC-USDT",
                12345,
                "long",
                "50000",
                "1",
                "0.1",
                1234567890,
            )
            .await
            .unwrap();

        let max_id = store.get_max_fill_id("BTC-USDT").await.unwrap();
        assert_eq!(max_id, Some(100));
    }
}
