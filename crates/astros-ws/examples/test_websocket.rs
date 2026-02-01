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

    let base_url = std::env::var("ASTROS_BASE_URL")
        .unwrap_or_else(|_| "https://api.astros.ag".to_string());
    let ws_url = std::env::var("ASTROS_WS_URL")
        .unwrap_or_else(|_| "wss://api.astros.ag/api/market/ws".to_string());
    let api_key = std::env::var("ASTROS_API_KEY")
        .expect("ASTROS_API_KEY not found in .env");
    let api_secret = std::env::var("ASTROS_API_SECRET")
        .expect("ASTROS_API_SECRET not found in .env");
    let account_symbol = std::env::var("ASTROS_ACCOUNT_SYMBOL").unwrap_or_else(|_| "USD".to_string());
    let pair = std::env::var("ASTROS_PAIR").unwrap_or_else(|_| "BTC-USD".to_string());

    // Sync server time first (CRITICAL for WebSocket subscriptions)
    println!("⏰ Synchronizing with server time...");
    let rest_client = astros_rest::AstrosRestClient::new(
        base_url,
        api_key.clone(),
        api_secret.clone(),
        None,
    );

    let time_offset = match rest_client.sync_server_time().await {
        Ok(server_time) => {
            let local_time = astros_rest::AstrosRestClient::now_ms();
            let offset = server_time - local_time;
            println!("✅ Server time synced!");
            println!("   Server time: {}", server_time);
            println!("   Local time:  {}", local_time);
            println!("   Offset:      {} ms", offset);
            println!();

            if offset.abs() > 1000 {
                println!("⚠️  WARNING: Time offset > 1 second.");
                println!("   This may indicate system clock drift.");
                println!("   Consider syncing system time with: sudo ntpdate -s time.nist.gov");
                println!();
            }

            offset
        }
        Err(e) => {
            println!("⚠️  Failed to sync server time: {}", e);
            println!("   Using offset = 0, but WebSocket may fail...");
            println!();
            0
        }
    };

    println!("🚀 Astros WebSocket Test");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    println!("WebSocket URL: {}", ws_url);
    println!("API Key: {}...", &api_key[..15]);
    println!("Time offset: {} ms", time_offset);
    println!();

    // Create event channel
    let (tx, mut rx) = mpsc::channel(100);

    // Create WebSocket client with time offset
    let client = Arc::new(WsClient::with_time_offset(
        ws_url,
        api_key,
        api_secret,
        tx,
        time_offset,
    ));

    // Add subscriptions
    println!("📡 Setting up subscriptions...");
    client.add_subscription(Subscription::Account {
        symbol: account_symbol.clone(),
    });
    client.add_subscription(Subscription::Entrust { pair: pair.clone() });
    client.add_subscription(Subscription::Position { pair: pair.clone() });
    client.add_subscription(Subscription::DealUser { pair: pair.clone() });
    println!("✅ Subscriptions added:");
    println!("   • Account ({})", account_symbol);
    println!("   • Orders ({})", pair);
    println!("   • Positions ({})", pair);
    println!("   • Trades ({})", pair);
    println!();

    // Start WebSocket client in background
    let client_clone = client.clone();
    tokio::spawn(async move {
        client_clone.start().await;
    });

    println!("🔌 Connecting to WebSocket...");
    println!();

    let mut event_count = 0;
    let mut ack_count = 0;
    let mut raw_error_count = 0;
    let expected_acks = 4;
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
                        ack_count += 1;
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
                    WsEvent::PublicKline(items) => {
                        println!("📈 Public Kline: {} item(s)", items.len());
                    }
                    WsEvent::PublicDepth(depth) => {
                        println!(
                            "📚 Public Depth: bids={} asks={}",
                            depth.bids.len(),
                            depth.asks.len()
                        );
                    }
                    WsEvent::PublicTrade(items) => {
                        println!("🧾 Public Trade: {} item(s)", items.len());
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
                        if let Some(success) = val.get("success").and_then(|v| v.as_bool()) {
                            if !success {
                                raw_error_count += 1;
                                let msg = val
                                    .get("msg")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown error");
                                println!("❌ Subscription error: {}", msg);
                            } else {
                                println!("✓ Raw success message");
                            }
                        } else {
                            println!("📦 Raw message: {}", serde_json::to_string_pretty(&val).unwrap_or_default());
                        }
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
    println!("Subscription ACKs: {}/{}", ack_count, expected_acks);
    println!("Subscription errors: {}", raw_error_count);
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
