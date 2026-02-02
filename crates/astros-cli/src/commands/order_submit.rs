use anyhow::{Context, Result};
use astros_config::{AstrosConfig, RunConfigBundle};
use astros_engine::{AstrosEngine, EngineConfig};
use astros_market::SnapshotMarketSpecStore;
use astros_orders_exec::{ExecutorConfig, OrdersExecutor};
use astros_types::{Intent, MatchType, Plan, PositionType};
use clap::Args;
use secrecy::ExposeSecret;
use std::path::PathBuf;
use tokio::sync::mpsc;

#[derive(Debug, Args)]
pub struct OrderSubmitCmd {
    /// Path to a JSON file containing Intent or Plan.
    #[arg(long)]
    pub intent: PathBuf,

    /// Optional run config path (uses app + include paths).
    #[arg(long)]
    pub run: Option<PathBuf>,

    /// Config environment name (used when --run is not provided).
    #[arg(long)]
    pub env: Option<String>,

    /// MarketSpec snapshot path (overrides run include / default).
    #[arg(long)]
    pub markets: Option<PathBuf>,

    /// Confirmation timeout in milliseconds.
    #[arg(long, default_value_t = 30000)]
    pub confirm_timeout_ms: u64,

    /// Fallback polling interval in milliseconds.
    #[arg(long, default_value_t = 1000)]
    pub fallback_poll_interval_ms: u64,

    /// Enable REST fallback on confirmation timeout.
    #[arg(long, default_value_t = false)]
    pub fallback_enabled: bool,

    /// Client order ID prefix.
    #[arg(long, default_value = "cli")]
    pub id_prefix: String,

    /// Default match type (1=GTC,2=IOC,3=FOK,4=POST_ONLY).
    #[arg(long)]
    pub default_match_type: Option<i32>,

    /// Default position type (3=one-way isolated,4=one-way cross).
    #[arg(long)]
    pub default_position_type: Option<i32>,
}

pub async fn run(cmd: OrderSubmitCmd) -> Result<()> {
    dotenvy::dotenv().ok();

    let (app_config, markets_path) = if let Some(run_path) = &cmd.run {
        let bundle = RunConfigBundle::load(run_path.to_str().context("run path")?)
            .context("load run config")?;
        let markets = cmd
            .markets
            .clone()
            .unwrap_or(bundle.paths.markets);
        (bundle.app, markets)
    } else {
        let env = cmd
            .env
            .clone()
            .or_else(|| std::env::var("ASTROS_ENV").ok())
            .unwrap_or_else(|| "dev".to_string());
        let config = AstrosConfig::load(&env).context("load config")?;
        let markets = cmd
            .markets
            .clone()
            .unwrap_or_else(|| PathBuf::from("config/markets/snapshot.json"));
        (config, markets)
    };

    let creds = app_config
        .credentials
        .clone()
        .context("ASTROS_API_KEY/ASTROS_API_SECRET not set")?;

    let market_specs = SnapshotMarketSpecStore::load_from_path(&markets_path)
        .context("load MarketSpec snapshot")?;

    let default_match_type = cmd
        .default_match_type
        .unwrap_or(app_config.execution.default_match_type);
    let match_type = MatchType::from_i32(default_match_type)
        .context("invalid default_match_type")?;
    let default_position_type = cmd
        .default_position_type
        .unwrap_or(app_config.execution.default_position_type);
    let position_type = PositionType::from_i32(default_position_type)
        .context("invalid default_position_type")?;

    let executor_config = ExecutorConfig {
        confirm_timeout_ms: cmd.confirm_timeout_ms,
        fallback_poll_interval_ms: cmd.fallback_poll_interval_ms,
        fallback_enabled: cmd.fallback_enabled || app_config.execution.fallback_enabled,
        default_leverage: app_config.execution.default_leverage,
        default_position_type: position_type,
        default_match_type: match_type,
        client_order_id_prefix: cmd.id_prefix.clone(),
    };

    let engine_config = EngineConfig {
        rest_base_url: app_config.network.rest_base_url.clone(),
        ws_url: app_config.network.ws_url.clone(),
        api_key: creds.api_key.clone(),
        api_secret: creds.api_secret.expose_secret().to_string(),
        db_path: app_config.db.path.clone(),
        accept_language: Some(app_config.network.accept_language.clone()),
        market_data: None,
    };

    let mut engine = AstrosEngine::new(engine_config)
        .await
        .context("engine init failed")?;

    let (executor_event_tx, executor_event_rx) = mpsc::channel(1000);
    engine.set_executor_event_tx(executor_event_tx);

    let rest = engine.rest().clone();
    let store = engine.store().clone();

    let mut executor = OrdersExecutor::new(
        rest,
        executor_event_rx,
        std::sync::Arc::new(market_specs),
        store,
        executor_config,
    );

    let engine_handle = tokio::spawn(async move { engine.run().await });

    let raw = std::fs::read_to_string(&cmd.intent).context("read intent file")?;
    let intents = match serde_json::from_str::<Plan>(&raw) {
        Ok(plan) => plan.intents,
        Err(_) => vec![serde_json::from_str::<Intent>(&raw).context("parse intent/plan")?],
    };

    for intent in intents {
        let result = executor.execute_intent(intent).await;
        match result {
            Ok(execution) => {
                println!("Execution status: {:?}", execution.status);
            }
            Err(err) => {
                eprintln!("Execution failed: {}", err);
            }
        }
    }

    engine_handle.abort();
    Ok(())
}
