//! Example: Test basic REST API functions
//!
//! This example tests:
//! 1. Server time synchronization
//! 2. Account balance retrieval
//! 3. List open orders
//! 4. Order history
//! 5. Fill history
//!
//! Usage:
//!   cargo run -p astros-rest --example test_basic_functions

use anyhow::Result;
use astros_types::{BalanceRequest, FillHistoryRequest, ListOrdersRequest, OrderHistoryRequest, PairName, Symbol};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());
    let api_key = std::env::var("ASTROS_API_KEY")
        .expect("ASTROS_API_KEY not found in .env");
    let api_secret = std::env::var("ASTROS_API_SECRET")
        .expect("ASTROS_API_SECRET not found in .env");
    let account_symbol = std::env::var("ASTROS_ACCOUNT_SYMBOL").unwrap_or_else(|_| "USD".to_string());
    let pair = std::env::var("ASTROS_PAIR").unwrap_or_else(|_| "BTC-USD".to_string());

    println!("🚀 Astros REST API Basic Functions Test");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    // Initialize client
    let client = astros_rest::AstrosRestClient::new(
        base_url,
        api_key.clone(),
        api_secret,
        None,
    );

    // Test 1: Sync server time
    println!("📡 Test 1: Server Time Synchronization");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    match client.sync_server_time().await {
        Ok(server_time) => {
            println!("✅ Server time synced: {}", server_time);
            let local_time = astros_rest::AstrosRestClient::now_ms();
            let offset = server_time - local_time;
            println!("   Local time: {}", local_time);
            println!("   Time offset: {} ms", offset);
        }
        Err(e) => {
            println!("❌ Failed to sync server time: {}", e);
            return Err(e.into());
        }
    }
    println!();

    // Test 2: Get account balance
    println!("💰 Test 2: Balance");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let balance_req = BalanceRequest {
        symbol: Symbol::from(account_symbol.as_str()),
        timestamp: None,
    };
    match client.balance_optional(balance_req).await {
        Ok(Some(balance)) => {
            println!("✅ Balance retrieved:");
            println!("   Symbol: {}", balance.symbol.as_str());
            println!("   Total: {}", balance.amount);
            println!("   Available: {}", balance.available_amount);
            println!("   Frozen: {}", balance.frozen_amount);
            println!("   Log ID: {}", balance.log_id.as_i64());
        }
        Ok(None) => {
            println!("✅ No balance data (data = null)");
        }
        Err(e) => {
            println!("❌ Failed to get balance: {}", e);
            if let Ok(raw) = client.balance_raw(BalanceRequest {
                symbol: Symbol::from(account_symbol.as_str()),
                timestamp: None,
            }).await {
                println!("   Raw balance data: {}", serde_json::to_string(&raw).unwrap_or_default());
            }
            println!("   This might be expected if you haven't deposited funds yet");
        }
    }
    println!();

    // Test 3: List open orders for pair
    println!("📊 Test 3: Open Orders ({})", pair);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let list_req = ListOrdersRequest {
        pair_name: PairName::from(pair.as_str()),
        page_no: Some(1),
        page_size: Some(10),
        begin_timestamp: None,
        end_timestamp: None,
        timestamp: None,
    };
    match client.list_open_orders_optional(list_req).await {
        Ok(Some(response)) => {
            if response.orders.is_empty() {
                println!("✅ No open orders (expected for new account)");
            } else {
                println!("✅ Found {} open order(s):", response.orders.len());
                for order in &response.orders {
                    println!("   Order ID: {}", order.entrust_id.as_i64());
                    println!("   Client ID: {}", order.client_order_id.as_str());
                    println!("   Price: {}, Qty: {}", order.price, order.quantity);
                    println!("   Status: {:?}", order.status);
                    println!("   ---");
                }
            }
        }
        Ok(None) => {
            println!("✅ No open orders (data = null)");
        }
        Err(e) => {
            println!("❌ Failed to list open orders: {}", e);
        }
    }
    println!();

    // Test 4: Get fill history
    println!("📈 Test 4: Fill History (last 10 fills, {})", pair);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let fill_req = FillHistoryRequest {
        pair_name: Some(PairName::from(pair.as_str())),
        symbol: None,
        begin_time: None,
        end_time: None,
        id_le: None,
        limit: Some(10),
        timestamp: None,
    };
    match client.fill_history_optional(fill_req).await {
        Ok(Some(response)) => {
            if response.fills.is_empty() {
                println!("✅ No fill history (expected for new account)");
            } else {
                println!("✅ Found {} fill(s):", response.fills.len());
                for fill in &response.fills {
                    println!("   Trade ID: {}", fill.id.as_i64());
                    println!("   Price: {}, Qty: {}", fill.price, fill.quantity);
                    println!("   Fee: {}", fill.fee);
                    println!("   Time: {}", fill.trade_time);
                    println!("   ---");
                }
            }
        }
        Ok(None) => {
            println!("✅ No fill history (data = null)");
        }
        Err(e) => {
            println!("❌ Failed to get fill history: {}", e);
        }
    }
    println!();

    // Test 5: Get order history
    println!("📜 Test 5: Order History (last 10 orders, {})", pair);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let history_req = OrderHistoryRequest {
        pair_name: Some(PairName::from(pair.as_str())),
        symbol: None,
        begin_time: None,
        end_time: None,
        id_le: None,
        limit: Some(10),
        sort: None,
        timestamp: None,
    };
    match client.order_history_optional(history_req).await {
        Ok(Some(response)) => {
            if response.orders.is_empty() {
                println!("✅ No order history (expected for new account)");
            } else {
                println!("✅ Found {} historical order(s):", response.orders.len());
                for order in &response.orders {
                    println!("   Order ID: {}", order.entrust_id.as_i64());
                    println!("   Price: {}, Qty: {}", order.price, order.quantity);
                    println!("   Status: {:?}", order.status);
                    println!("   Time: {}", order.create_time);
                    println!("   ---");
                }
            }
        }
        Ok(None) => {
            println!("✅ No order history (data = null)");
        }
        Err(e) => {
            println!("❌ Failed to get order history: {}", e);
        }
    }
    println!();

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("✅ Basic REST API tests completed!");
    println!();
    println!("Next steps:");
    println!("  - Review the data above");
    println!("  - Try placing a test order (use small amounts!)");
    println!("  - Test WebSocket for real-time data");

    Ok(())
}
