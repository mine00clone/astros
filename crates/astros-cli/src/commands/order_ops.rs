use anyhow::{Context, Result};
use astros_config::{AstrosConfig, RunConfigBundle};
use astros_rest::AstrosRestClient;
use astros_types::{CancelAllRequest, ListOrdersRequest, PairName};
use clap::{Args, ValueEnum};
use secrecy::ExposeSecret;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OrderSide {
    Long,
    Short,
    Both,
}

#[derive(Debug, Args)]
pub struct CancelOrdersCmd {
    /// Optional run config path (uses app + include paths).
    #[arg(long)]
    pub run: Option<PathBuf>,

    /// Config environment name (used when --run is not provided).
    #[arg(long)]
    pub env: Option<String>,

    /// Pair name (e.g. SUI-USD). Optional if --all is set.
    #[arg(long)]
    pub pair: Option<String>,

    /// Cancel side: long, short, or both.
    #[arg(long, value_enum, default_value_t = OrderSide::Both)]
    pub side: OrderSide,

    /// Cancel all pairs and sides (ignores --pair and --side).
    #[arg(long, default_value_t = false)]
    pub all: bool,
}

#[derive(Debug, Args)]
pub struct CancelOrderCmd {
    /// Optional run config path (uses app + include paths).
    #[arg(long)]
    pub run: Option<PathBuf>,

    /// Config environment name (used when --run is not provided).
    #[arg(long)]
    pub env: Option<String>,

    /// Order ID to cancel.
    #[arg(long)]
    pub order_id: Option<i64>,

    /// Client order ID to cancel.
    #[arg(long)]
    pub client_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct OpenOrdersCmd {
    /// Optional run config path (uses app + include paths).
    #[arg(long)]
    pub run: Option<PathBuf>,

    /// Config environment name (used when --run is not provided).
    #[arg(long)]
    pub env: Option<String>,

    /// Pair name (e.g. SUI-USD). If omitted, reads ASTROS_PAIR.
    #[arg(long)]
    pub pair: Option<String>,

    /// Page number.
    #[arg(long, default_value_t = 1)]
    pub page_no: i32,

    /// Page size.
    #[arg(long, default_value_t = 50)]
    pub page_size: i32,
}

#[derive(Debug, Args)]
pub struct MatchHistoryCmd {
    /// Optional run config path (uses app + include paths).
    #[arg(long)]
    pub run: Option<PathBuf>,

    /// Config environment name (used when --run is not provided).
    #[arg(long)]
    pub env: Option<String>,

    /// Pair name (e.g. SUI-USD). If omitted, reads ASTROS_PAIR.
    #[arg(long)]
    pub pair: Option<String>,

    /// Page number.
    #[arg(long, default_value_t = 1)]
    pub page_no: i32,

    /// Page size.
    #[arg(long, default_value_t = 50)]
    pub page_size: i32,
}

fn load_app_config(run: &Option<PathBuf>, env: &Option<String>) -> Result<AstrosConfig> {
    if let Some(run_path) = run {
        let bundle = RunConfigBundle::load(run_path.to_str().context("run path")?)
            .context("load run config")?;
        Ok(bundle.app)
    } else {
        let env = env
            .clone()
            .or_else(|| std::env::var("ASTROS_ENV").ok())
            .unwrap_or_else(|| "dev".to_string());
        AstrosConfig::load(&env).context("load config")
    }
}

fn build_rest(config: &AstrosConfig) -> Result<AstrosRestClient> {
    let creds = config
        .credentials
        .clone()
        .context("ASTROS_API_KEY/ASTROS_API_SECRET not set")?;
    Ok(AstrosRestClient::new(
        config.network.rest_base_url.clone(),
        creds.api_key,
        creds.api_secret.expose_secret().to_string(),
        Some(config.network.accept_language.clone()),
    ))
}

pub async fn cancel_orders(cmd: CancelOrdersCmd) -> Result<()> {
    let app_config = load_app_config(&cmd.run, &cmd.env)?;
    let client = build_rest(&app_config)?;

    if cmd.all {
        let response = client
            .cancel_all_raw(CancelAllRequest {
                pair_name: None,
                is_long: None,
                timestamp: None,
            })
            .await?;
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    let pair = cmd
        .pair
        .or_else(|| std::env::var("ASTROS_PAIR").ok())
        .context("pair not set (use --pair or ASTROS_PAIR)")?;
    let pair = PairName::from(pair.as_str());

    let mut results = Vec::new();
    match cmd.side {
        OrderSide::Long => {
            results.push(
                client
                    .cancel_all_raw(CancelAllRequest {
                        pair_name: Some(pair),
                        is_long: Some(true),
                        timestamp: None,
                    })
                    .await?,
            );
        }
        OrderSide::Short => {
            results.push(
                client
                    .cancel_all_raw(CancelAllRequest {
                        pair_name: Some(pair),
                        is_long: Some(false),
                        timestamp: None,
                    })
                    .await?,
            );
        }
        OrderSide::Both => {
            results.push(
                client
                    .cancel_all_raw(CancelAllRequest {
                        pair_name: Some(pair.clone()),
                        is_long: Some(true),
                        timestamp: None,
                    })
                    .await?,
            );
            results.push(
                client
                    .cancel_all_raw(CancelAllRequest {
                        pair_name: Some(pair),
                        is_long: Some(false),
                        timestamp: None,
                    })
                    .await?,
            );
        }
    }

    println!("{}", serde_json::to_string_pretty(&results)?);
    Ok(())
}

pub async fn cancel_order(cmd: CancelOrderCmd) -> Result<()> {
    let app_config = load_app_config(&cmd.run, &cmd.env)?;
    let client = build_rest(&app_config)?;

    match (cmd.order_id, cmd.client_id) {
        (Some(order_id), None) => {
            let ok = client.cancel_order(astros_types::OrderId::new(order_id)).await?;
            println!("{}", serde_json::to_string_pretty(&ok)?);
        }
        (None, Some(client_id)) => {
            let ok = client
                .cancel_order_by_client_id(astros_types::ClientOrderId::new(client_id))
                .await?;
            println!("{}", serde_json::to_string_pretty(&ok)?);
        }
        _ => {
            anyhow::bail!("specify either --order-id or --client-id (not both)");
        }
    }

    Ok(())
}

pub async fn open_orders(cmd: OpenOrdersCmd) -> Result<()> {
    let app_config = load_app_config(&cmd.run, &cmd.env)?;
    let client = build_rest(&app_config)?;

    let pair = cmd
        .pair
        .or_else(|| std::env::var("ASTROS_PAIR").ok())
        .context("pair not set (use --pair or ASTROS_PAIR)")?;
    let pair = PairName::from(pair.as_str());

    let response = client
        .list_open_orders_raw(ListOrdersRequest {
            pair_name: pair,
            page_no: Some(cmd.page_no),
            page_size: Some(cmd.page_size),
            begin_timestamp: None,
            end_timestamp: None,
            timestamp: None,
        })
        .await?;

    println!("{}", serde_json::to_string_pretty(&response)?);
    Ok(())
}

pub async fn match_history(cmd: MatchHistoryCmd) -> Result<()> {
    let app_config = load_app_config(&cmd.run, &cmd.env)?;
    let client = build_rest(&app_config)?;

    let pair = cmd
        .pair
        .or_else(|| std::env::var("ASTROS_PAIR").ok())
        .context("pair not set (use --pair or ASTROS_PAIR)")?;
    let pair = PairName::from(pair.as_str());

    let response = client
        .match_pair_list_raw(pair, Some(cmd.page_no), Some(cmd.page_size))
        .await?;

    println!("{}", serde_json::to_string_pretty(&response)?);
    Ok(())
}
