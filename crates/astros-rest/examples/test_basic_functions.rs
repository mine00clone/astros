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

    // Test 2: Get USDT balance
    println!("💰 Test 2: USDT Balance");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let balance_req = BalanceRequest {
        symbol: Symbol::from("USDT"),
        timestamp: None,
    };
    match client.balance(balance_req).await {
        Ok(balance) => {
            println!("✅ Balance retrieved:");
            println!("   Symbol: {}", balance.symbol.as_str());
            println!("   Total: {}", balance.amount);
            println!("   Available: {}", balance.available_amount);
            println!("   Frozen: {}", balance.frozen_amount);
            println!("   Log ID: {}", balance.log_id.as_i64());
        }
        Err(e) => {
            println!("❌ Failed to get balance: {}", e);
            println!("   This might be expected if you haven't deposited funds yet");
        }
    }
    println!();

    // Test 3: List open orders for BTC-USDT-PERP
    println!("📊 Test 3: Open Orders (BTC-USDT-PERP)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let list_req = ListOrdersRequest {
        pair_name: PairName::from("BTC-USDT-PERP"),
        page_no: Some(1),
        page_size: Some(10),
        begin_timestamp: None,
        end_timestamp: None,
        timestamp: None,
    };
    match client.list_open_orders(list_req).await {
        Ok(response) => {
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
        Err(e) => {
            println!("❌ Failed to list open orders: {}", e);
        }
    }
    println!();

    // Test 4: Get fill history
    println!("📈 Test 4: Fill History (last 10 fills)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let fill_req = FillHistoryRequest {
        pair_name: Some(PairName::from("BTC-USDT-PERP")),
        symbol: None,
        begin_time: None,
        end_time: None,
        id_le: None,
        limit: Some(10),
        timestamp: None,
    };
    match client.fill_history(fill_req).await {
        Ok(response) => {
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
        Err(e) => {
            println!("❌ Failed to get fill history: {}", e);
        }
    }
    println!();

    // Test 5: Get order history
    println!("📜 Test 5: Order History (last 10 orders)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    let history_req = OrderHistoryRequest {
        pair_name: Some(PairName::from("BTC-USDT-PERP")),
        symbol: None,
        begin_time: None,
        end_time: None,
        id_le: None,
        limit: Some(10),
        sort: None,
        timestamp: None,
    };
    match client.order_history(history_req).await {
        Ok(response) => {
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
