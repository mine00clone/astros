//! # astros-config
//!
//! Configuration management for Astros trading system.
//!
//! This crate loads configuration from:
//! 1. TOML files (config/default.toml + environment-specific)
//! 2. Environment variables (.env file)
//! 3. Environment variable overrides
//!
//! ## Usage
//!
//! ```no_run
//! use astros_config::AstrosConfig;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let config = AstrosConfig::load("mainnet")?;
//! println!("REST base URL: {}", config.network.rest_base_url);
//! # Ok(())
//! # }
//! ```

use config::{Config, ConfigError, Environment, File};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use std::path::Path;

pub mod run_config;

pub use run_config::*;

/// Main configuration structure
#[derive(Debug, Clone, Deserialize)]
pub struct AstrosConfig {
    pub network: NetworkConfig,
    pub trading: TradingConfig,
    pub execution: ExecutionConfig,
    pub db: DatabaseConfig,
    pub ws: WebSocketConfig,
    pub rest: RestConfig,
    pub reconcile: ReconcileConfig,
    pub history: HistoryConfig,
    pub market_data: MarketDataConfig,
    pub logging: LoggingConfig,

    /// API credentials (loaded from environment)
    #[serde(skip)]
    pub credentials: Option<Credentials>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NetworkConfig {
    pub rest_base_url: String,
    pub ws_url: String,
    pub accept_language: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradingConfig {
    pub pairs: Vec<String>,
    pub account_symbols: Vec<String>,
    pub position_type: i32,
    pub leverage: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExecutionConfig {
    pub default_leverage: i32,
    pub default_position_type: i32,
    pub default_match_type: i32,
    pub fallback_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub path: String,
    pub busy_timeout_ms: u64,
    pub wal_mode: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebSocketConfig {
    pub reconnect_max_backoff_ms: u64,
    pub ping_interval_ms: u64,
    pub connect_timeout_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RestConfig {
    pub timeout_ms: u64,
    pub rate_limit_per_sec: u32,
    pub max_retries: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReconcileConfig {
    pub open_orders_interval_ms: u64,
    pub balance_interval_ms: u64,
    pub positions_interval_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HistoryConfig {
    pub fills_poll_interval_ms: u64,
    pub orders_history_poll_interval_ms: u64,
    pub max_records_per_query: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarketDataConfig {
    pub enabled: bool,
    pub pairs: Vec<String>,
    pub interval_ms: u64,
    pub kline_period: String,
    pub trades_limit: u32,
    pub depth_limit: u32,
    pub kline_limit: u32,
    pub funding_history_limit: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

/// API credentials (kept separate and secured)
#[derive(Debug, Clone)]
pub struct Credentials {
    pub api_key: String,
    pub api_secret: SecretString,
}

impl Credentials {
    pub fn api_secret_str(&self) -> &str {
        self.api_secret.expose_secret()
    }
}

impl AstrosConfig {
    /// Load configuration for the specified environment
    ///
    /// # Arguments
    ///
    /// * `env` - Environment name (e.g., "mainnet", "dev")
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use astros_config::AstrosConfig;
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = AstrosConfig::load("mainnet")?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn load(env: &str) -> Result<Self, ConfigError> {
        // Try to load .env file (optional)
        let _ = dotenvy::dotenv();

        let config = Config::builder()
            // Start with default configuration
            .add_source(File::with_name("config/default").required(false))
            // Add environment-specific configuration
            .add_source(File::with_name(&format!("config/{}", env)).required(false))
            // Add environment variables with prefix ASTROS_
            // e.g., ASTROS_NETWORK__REST_BASE_URL
            .add_source(
                Environment::with_prefix("ASTROS")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?;

        let mut astros_config: Self = config.try_deserialize()?;

        // Load credentials from environment
        astros_config.credentials = Credentials::from_env();

        Ok(astros_config)
    }

    /// Load configuration with custom config directory
    pub fn load_with_dir(env: &str, config_dir: &str) -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv();

        let config = Config::builder()
            .add_source(File::with_name(&format!("{}/default", config_dir)).required(false))
            .add_source(File::with_name(&format!("{}/{}", config_dir, env)).required(false))
            .add_source(
                Environment::with_prefix("ASTROS")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?;

        let mut astros_config: Self = config.try_deserialize()?;
        astros_config.credentials = Credentials::from_env();

        Ok(astros_config)
    }

    /// Load configuration from a single TOML/JSON file.
    pub fn load_from_file(path: &Path) -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv();

        let config = Config::builder()
            .add_source(File::from(path))
            .add_source(
                Environment::with_prefix("ASTROS")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?;

        let mut astros_config: Self = config.try_deserialize()?;
        astros_config.credentials = Credentials::from_env();

        Ok(astros_config)
    }
}

impl Credentials {
    /// Load credentials from environment variables
    ///
    /// Reads:
    /// - ASTROS_API_KEY
    /// - ASTROS_API_SECRET
    pub fn from_env() -> Option<Self> {
        let api_key = std::env::var("ASTROS_API_KEY").ok()?;
        let api_secret = std::env::var("ASTROS_API_SECRET").ok()?;

        Some(Self {
            api_key,
            api_secret: SecretString::new(api_secret),
        })
    }

    /// Check if credentials are present
    pub fn is_configured() -> bool {
        std::env::var("ASTROS_API_KEY").is_ok() && std::env::var("ASTROS_API_SECRET").is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_deserialization() {
        // Test that we can deserialize a minimal config
        let config_str = r#"
            [network]
            rest_base_url = "https://api.example.com"
            ws_url = "wss://api.example.com/ws"
            accept_language = "en-US"

            [trading]
            pairs = ["ETH-USD"]
            account_symbols = ["USD"]
            position_type = 3
            leverage = 5

            [execution]
            default_leverage = 5
            default_position_type = 3
            default_match_type = 1
            fallback_enabled = false

            [db]
            path = "test.db"
            busy_timeout_ms = 5000
            wal_mode = true

            [ws]
            reconnect_max_backoff_ms = 30000
            ping_interval_ms = 15000
            connect_timeout_ms = 10000

            [rest]
            timeout_ms = 8000
            rate_limit_per_sec = 10
            max_retries = 3

            [reconcile]
            open_orders_interval_ms = 5000
            balance_interval_ms = 3000
            positions_interval_ms = 8000

            [history]
            fills_poll_interval_ms = 15000
            orders_history_poll_interval_ms = 60000
            max_records_per_query = 500

            [market_data]
            enabled = false
            pairs = ["BTC-USD"]
            interval_ms = 15000
            kline_period = "1HOUR"
            trades_limit = 50
            depth_limit = 20
            kline_limit = 20
            funding_history_limit = 100

            [logging]
            level = "info"
            format = "pretty"
        "#;

        let config: AstrosConfig = toml::from_str(config_str).unwrap();
        assert_eq!(config.network.rest_base_url, "https://api.example.com");
        assert_eq!(config.trading.pairs.len(), 1);
        assert_eq!(config.rest.timeout_ms, 8000);
    }

    #[test]
    fn test_credentials_env() {
        // This test would require setting environment variables
        // In practice, you'd use a test framework like `serial_test`
        // or mock environment variables
    }
}
