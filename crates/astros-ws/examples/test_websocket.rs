//! Example: Test WebSocket connection and subscriptions
//!
//! This example tests:
//! 1. WebSocket connection to Astros API
//! 2. Authentication with API credentials
//! 3. Subscription to account, order, and position updates
//!
//! Usage:
//!   cargo run -p astros-ws --example test_websocket

use astros_ws::{Subscription, WsClient, WsEvent};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let ws_url = std::env::var("ASTROS_WS_URL")
        .unwrap_or_else(|_| "wss://api.astros.ag/ws".to_string());
    let api_key = std::env::var("ASTROS_API_KEY")
        .expect("ASTROS_API_KEY not found in .env");
    let api_secret = std::env::var("ASTROS_API_SECRET")
        .expect("ASTROS_API_SECRET not found in .env");

    println!("🚀 Astros WebSocket Test");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    println!("WebSocket URL: {}", ws_url);
    println!("API Key: {}...", &api_key[..15]);
    println!();

    // Create event channel
    let (tx, mut rx) = mpsc::channel(100);

    // Create WebSocket client
    let client = Arc::new(WsClient::new(
        ws_url,
        api_key,
        api_secret,
        tx,
    ));

    // Add subscriptions
    println!("📡 Setting up subscriptions...");
    client.add_subscription(Subscription::Account {
        symbol: "USDT".to_string(),
    });
    client.add_subscription(Subscription::Entrust {
        pair: "BTC-USDT-PERP".to_string(),
    });
    client.add_subscription(Subscription::Position {
        pair: "BTC-USDT-PERP".to_string(),
    });
    client.add_subscription(Subscription::DealUser {
        pair: "BTC-USDT-PERP".to_string(),
    });
    println!("✅ Subscriptions added:");
    println!("   • Account (USDT)");
    println!("   • Orders (BTC-USDT-PERP)");
    println!("   • Positions (BTC-USDT-PERP)");
    println!("   • Trades (BTC-USDT-PERP)");
    println!();

    // Start WebSocket client in background
    let client_clone = client.clone();
    tokio::spawn(async move {
        client_clone.start().await;
    });

    println!("🔌 Connecting to WebSocket...");
    println!();

    let mut event_count = 0;
    let max_runtime = Duration::from_secs(30);
    let start_time = std::time::Instant::now();

    // Listen for events
    while start_time.elapsed() < max_runtime {
        tokio::select! {
            Some(event) = rx.recv() => {
                event_count += 1;
                match event {
                    WsEvent::Reconnected => {
                        println!("✅ WebSocket connected!");
                        println!();
                        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                        println!("📊 Waiting for events (30 seconds)...");
                        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                        println!();
                    }
                    WsEvent::Ack(_msg) => {
                        println!("✓ Subscription acknowledged");
                    }
                    WsEvent::Account(account) => {
                        println!("💰 Account Update:");
                        println!("   Symbol: {}", account.symbol.as_str());
                        println!("   Available: {}", account.available_amount);
                        println!("   Frozen: {}", account.frozen_amount);
                        println!("   Total: {}", account.total());
                        println!();
                    }
                    WsEvent::Entrust(order) => {
                        println!("📝 Order Update:");
                        println!("   Order ID: {}", order.entrust_id.as_i64());
                        println!("   Client ID: {}", order.client_order_id.as_str());
                        println!("   Pair: {}", order.pair_name.as_str());
                        println!("   Direction: {:?}", order.direction);
                        println!("   Change: {:?}", order.change_type);
                        println!("   Price: {}, Qty: {}", order.price, order.quantity);
                        println!("   Filled: {}", order.deal_quantity);
                        println!();
                    }
                    WsEvent::Position(pos) => {
                        println!("📍 Position Update:");
                        println!("   Pair: {}", pos.pair_name.as_str());
                        println!("   Direction: {:?}", pos.direction);
                        println!("   Quantity: {}", pos.quantity);
                        println!("   Entry Price: {}", pos.entry_price);
                        println!("   Unrealized PnL: {}", pos.unrealized_pnl);
                        println!("   Leverage: {}x", pos.leverage);
                        println!();
                    }
                    WsEvent::DealUser(trade) => {
                        println!("💹 Trade Update:");
                        println!("   Order ID: {}", trade.entrust_id.as_i64());
                        println!("   Client ID: {}", trade.client_order_id.as_str());
                        println!("   Pair: {}", trade.pair_name.as_str());
                        println!("   Direction: {:?}", trade.direction);
                        println!("   Price: {}", trade.price);
                        println!("   Quantity: {}", trade.quantity);
                        println!("   Fee: {} {}", trade.fee, trade.fee_currency.as_str());
                        if let Some(pnl) = trade.realized_pnl {
                            println!("   Realized PnL: {}", pnl);
                        }
                        println!();
                    }
                    WsEvent::Error(e) => {
                        println!("❌ Error: {}", e);
                    }
                    WsEvent::Disconnected => {
                        println!("⚠️  Disconnected");
                    }
                    WsEvent::Reconnecting => {
                        println!("🔄 Reconnecting...");
                    }
                    WsEvent::Raw(val) => {
                        println!("📦 Raw message: {}", serde_json::to_string_pretty(&val).unwrap_or_default());
                        println!();
                    }
                }
            }
            _ = sleep(Duration::from_millis(100)) => {
                // Continue waiting
            }
        }
    }

    println!();
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("✅ WebSocket test completed!");
    println!();
    println!("Events received: {}", event_count);
    println!();
    println!("Notes:");
    println!("  - If you see subscription acknowledgments, the connection is working");
    println!("  - Account/Position/Order events will only appear if you have:");
    println!("    • Funds deposited (for Account events)");
    println!("    • Open positions (for Position events)");
    println!("    • Active orders (for Order events)");
    println!("    • Recent trades (for Trade events)");

    Ok(())
}
