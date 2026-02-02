//! Astros CLI - Command line tool for Astros Perpetual API
//!
//! Features:
//! - API key generation (apply/list/remove)
//! - API key verification
//! - Account management

use anyhow::{Context, Result};
use astros_apikey::{ApiKeyClient, ApplyRequest, ListRequest, RemoveRequest};
use astros_rest::AstrosRestClient;
use astros_sui::{msg_create_api_key, msg_delete_api_key, msg_list_api_keys, SuiEd25519};
use clap::{Parser, Subcommand};
mod commands;

#[derive(Parser)]
#[command(name = "astros")]
#[command(version, about = "Astros Perpetual CLI - API key management and trading tools")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage Astros API keys (apply/list/remove/verify)
    Apikey {
        #[command(subcommand)]
        cmd: ApiKeyCmd,
    },
    /// Submit orders from a plan/intent file
    Order {
        #[command(subcommand)]
        cmd: OrderCmd,
    },
}

#[derive(Subcommand)]
enum ApiKeyCmd {
    /// Create a new API key
    Apply {
        /// API key label (4-64 characters)
        #[arg(long)]
        label: String,

        /// Sui private key (suiprivkey1... or base64). If omitted, reads from SUI_PRIVATE_KEY env var
        #[arg(long, env = "SUI_PRIVATE_KEY")]
        private_key: String,

        /// IP whitelist (comma-separated): "1.2.3.4,5.6.7.8"
        #[arg(long)]
        ip_whitelist: Option<String>,

        /// Base URL (default: https://api.astros.ag)
        #[arg(long, env = "ASTROS_BASE_URL", default_value = "https://api.astros.ag")]
        base_url: String,

        /// Use server time from /api/third/info/time (recommended to avoid timestamp drift)
        #[arg(long, default_value_t = true)]
        use_server_time: bool,

        /// Dry-run: show signature and curl command without sending request
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },

    /// List all API keys for this wallet
    List {
        #[arg(long, env = "SUI_PRIVATE_KEY")]
        private_key: String,

        #[arg(long, env = "ASTROS_BASE_URL", default_value = "https://api.astros.ag")]
        base_url: String,

        #[arg(long, default_value_t = true)]
        use_server_time: bool,
    },

    /// Remove an API key
    Remove {
        #[arg(long, env = "SUI_PRIVATE_KEY")]
        private_key: String,

        /// API key to delete
        #[arg(long)]
        api_key: String,

        #[arg(long, env = "ASTROS_BASE_URL", default_value = "https://api.astros.ag")]
        base_url: String,

        #[arg(long, default_value_t = true)]
        use_server_time: bool,
    },

    /// Verify an API key by making a test REST API call
    Verify {
        /// API key
        #[arg(long, env = "ASTROS_API_KEY")]
        api_key: String,

        /// API secret
        #[arg(long, env = "ASTROS_API_SECRET")]
        api_secret: String,

        #[arg(long, env = "ASTROS_BASE_URL", default_value = "https://api.astros.ag")]
        base_url: String,
    },
}

#[derive(Subcommand)]
enum OrderCmd {
    /// Submit an intent/plan file using OrdersExecutor
    Submit(commands::order_submit::OrderSubmitCmd),
    /// Cancel orders (pair + side, or all)
    CancelOrders(commands::order_ops::CancelOrdersCmd),
    /// Cancel a single order by ID or client ID
    CancelOrder(commands::order_ops::CancelOrderCmd),
    /// List open orders
    OpenOrders(commands::order_ops::OpenOrdersCmd),
    /// Fetch match history
    MatchHistory(commands::order_ops::MatchHistoryCmd),
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let cli = Cli::parse();

    match cli.cmd {
        Commands::Apikey { cmd } => match cmd {
            ApiKeyCmd::Apply {
                label,
                private_key,
                ip_whitelist,
                base_url,
                use_server_time,
                dry_run,
            } => {
                let sui = SuiEd25519::from_private_key_str(&private_key)
                    .context("Failed to parse SUI_PRIVATE_KEY. Expected suiprivkey1... or Base64 format")?;
                let client = ApiKeyClient::new(&base_url);

                let ts = if use_server_time {
                    client.server_time_ms().await.unwrap_or_else(|_| now_ms())
                } else {
                    now_ms()
                };

                let msg = msg_create_api_key(&label, ts);
                let sig = sui.sign_personal_message_base64(&msg)?;

                let req = ApplyRequest {
                    address: sui.address.clone(),
                    label: label.clone(),
                    ip_whitelist: ip_whitelist.clone(),
                    timestamp: ts,
                    signature: sig.clone(),
                };

                if dry_run {
                    println!("=== Dry Run Mode ===");
                    println!("Address:   {}", sui.address);
                    println!("Label:     {}", label);
                    println!("Timestamp: {}", ts);
                    println!("\nMessage to sign:");
                    println!("{}\n", msg);
                    println!("Signature (base64): {}\n", sig);
                    println!("=== Request JSON ===");
                    println!("{}\n", serde_json::to_string_pretty(&req)?);

                    println!("=== Equivalent curl command ===");
                    let url = format!("{}/api/contract-sub-provider/user/apikey/apply", base_url.trim_end_matches('/'));
                    println!(
                        "curl -X POST '{}' \\\n  -H 'Content-Type: application/json' \\\n  -d '{}'",
                        url,
                        serde_json::to_string(&req)?
                    );
                    return Ok(());
                }

                println!("📝 Applying for API key...");
                let res = client.apply(req).await?;

                println!("\n✅ API Key Created Successfully!");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                println!("API Key:    {}", res.api_key);
                println!("API Secret: {}", res.api_secret);
                println!("Label:      {}", res.label);
                println!("Created:    {}", res.create_time);
                println!("Status:     {}", res.status);
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                println!("\n⚠️  IMPORTANT:");
                println!("   • API Secret is shown ONLY ONCE - save it securely!");
                println!("   • Add to .env file:");
                println!("     ASTROS_API_KEY={}", res.api_key);
                println!("     ASTROS_API_SECRET={}", res.api_secret);
                println!("   • API keys may require approval (1-2 business days)");
                println!("   • Use 'astros apikey verify' to check if key is active");
            }

            ApiKeyCmd::List {
                private_key,
                base_url,
                use_server_time,
            } => {
                let sui = SuiEd25519::from_private_key_str(&private_key)?;
                let client = ApiKeyClient::new(&base_url);
                let ts = if use_server_time {
                    client.server_time_ms().await.unwrap_or_else(|_| now_ms())
                } else {
                    now_ms()
                };

                let msg = msg_list_api_keys(ts);
                let sig = sui.sign_personal_message_base64(&msg)?;
                let req = ListRequest {
                    address: sui.address.clone(),
                    timestamp: ts,
                    signature: sig,
                };

                println!("📋 Fetching API keys for address: {}", sui.address);
                let v = client.list(req).await?;
                println!("\n{}", serde_json::to_string_pretty(&v)?);
            }

            ApiKeyCmd::Remove {
                private_key,
                api_key,
                base_url,
                use_server_time,
            } => {
                let sui = SuiEd25519::from_private_key_str(&private_key)?;
                let client = ApiKeyClient::new(&base_url);
                let ts = if use_server_time {
                    client.server_time_ms().await.unwrap_or_else(|_| now_ms())
                } else {
                    now_ms()
                };

                let msg = msg_delete_api_key(&api_key, ts);
                let sig = sui.sign_personal_message_base64(&msg)?;
                let req = RemoveRequest {
                    address: sui.address.clone(),
                    api_key: api_key.clone(),
                    timestamp: ts,
                    signature: sig,
                };

                println!("🗑️  Removing API key: {}", api_key);
                let ok = client.remove(req).await?;

                if ok {
                    println!("✅ API key removed successfully");
                } else {
                    println!("❌ Failed to remove API key");
                }
            }

            ApiKeyCmd::Verify {
                api_key,
                api_secret,
                base_url,
            } => {
                println!("🔍 Verifying API key: {}", api_key);

                let rest_client = AstrosRestClient::new(
                    base_url,
                    api_key.clone(),
                    api_secret,
                    None,
                );

                // Sync server time
                match rest_client.sync_server_time().await {
                    Ok(server_time) => {
                        println!("✅ Server time synced: {}", server_time);
                    }
                    Err(e) => {
                        println!("❌ Failed to sync server time: {}", e);
                        println!("\nPossible reasons:");
                        println!("  • API key not yet approved");
                        println!("  • Invalid API key or secret");
                        println!("  • Network/connectivity issues");
                        return Err(e.into());
                    }
                }

                println!("\n✅ API Key is VALID and ACTIVE!");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                println!("You can now use this API key for trading.");
            }
        },
        Commands::Order { cmd } => match cmd {
            OrderCmd::Submit(cmd) => {
                commands::order_submit::run(cmd).await?;
            }
            OrderCmd::CancelOrders(cmd) => {
                commands::order_ops::cancel_orders(cmd).await?;
            }
            OrderCmd::CancelOrder(cmd) => {
                commands::order_ops::cancel_order(cmd).await?;
            }
            OrderCmd::OpenOrders(cmd) => {
                commands::order_ops::open_orders(cmd).await?;
            }
            OrderCmd::MatchHistory(cmd) => {
                commands::order_ops::match_history(cmd).await?;
            }
        },
    }

    Ok(())
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64
}
