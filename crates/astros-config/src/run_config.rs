//! Run config loader and path resolver.

use crate::AstrosConfig;
use config::{Config, ConfigError, File};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct RunConfig {
    pub mode: String,
    #[serde(default)]
    pub requires_env: Option<String>,
    pub include: RunConfigInclude,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RunConfigInclude {
    pub app: String,
    pub profile: String,
    pub markets: String,
    pub universe: String,
    pub strategy: String,
    pub plan: String,
    pub risk: String,
}

#[derive(Debug, Clone)]
pub struct ResolvedRunConfig {
    pub app: PathBuf,
    pub profile: PathBuf,
    pub markets: PathBuf,
    pub universe: PathBuf,
    pub strategy: PathBuf,
    pub plan: PathBuf,
    pub risk: PathBuf,
}

#[derive(Debug)]
pub struct RunConfigBundle {
    pub run: RunConfig,
    pub paths: ResolvedRunConfig,
    pub app: AstrosConfig,
    pub profile: Config,
    pub markets: Config,
    pub universe: Config,
    pub strategy: Config,
    pub plan: Config,
    pub risk: Config,
}

impl RunConfig {
    pub fn load(path: &str) -> Result<Self, ConfigError> {
        let cfg = Config::builder()
            .add_source(File::from(Path::new(path)))
            .build()?;
        cfg.try_deserialize()
    }

    pub fn resolve_paths(&self, run_path: &str) -> ResolvedRunConfig {
        let base_dir = Path::new(run_path)
            .parent()
            .unwrap_or_else(|| Path::new("."));

        ResolvedRunConfig {
            app: resolve_path(base_dir, &self.include.app),
            profile: resolve_path(base_dir, &self.include.profile),
            markets: resolve_path(base_dir, &self.include.markets),
            universe: resolve_path(base_dir, &self.include.universe),
            strategy: resolve_path(base_dir, &self.include.strategy),
            plan: resolve_path(base_dir, &self.include.plan),
            risk: resolve_path(base_dir, &self.include.risk),
        }
    }

    pub fn ensure_live_guard(&self) -> Result<(), ConfigError> {
        if self.mode != "live" {
            return Ok(());
        }

        let env_key = self
            .requires_env
            .as_deref()
            .ok_or_else(|| ConfigError::Message("requires_env must be set for live mode".into()))?;

        let allowed = std::env::var(env_key)
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        if !allowed {
            return Err(ConfigError::Message(format!(
                "live mode requires env flag: {}=true",
                env_key
            )));
        }

        Ok(())
    }
}

impl RunConfigBundle {
    pub fn load(path: &str) -> Result<Self, ConfigError> {
        let run = RunConfig::load(path)?;
        run.ensure_live_guard()?;
        let paths = run.resolve_paths(path);

        ensure_execution_section(&paths.app)?;
        let app = AstrosConfig::load_from_file(&paths.app)?;
        let profile = load_config(&paths.profile)?;
        let markets = load_config(&paths.markets)?;
        let universe = load_config(&paths.universe)?;
        let strategy = load_config(&paths.strategy)?;
        let plan = load_config(&paths.plan)?;
        let risk = load_config(&paths.risk)?;

        Ok(Self {
            run,
            paths,
            app,
            profile,
            markets,
            universe,
            strategy,
            plan,
            risk,
        })
    }
}

fn resolve_path(base_dir: &Path, raw: &str) -> PathBuf {
    let path = Path::new(raw);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base_dir.join(path)
    }
}

fn load_config(path: &Path) -> Result<Config, ConfigError> {
    Config::builder()
        .add_source(File::from(path))
        .build()
}

fn ensure_execution_section(path: &Path) -> Result<(), ConfigError> {
    let cfg = Config::builder().add_source(File::from(path)).build()?;
    if cfg.get_table("execution").is_err() {
        return Err(ConfigError::Message(
            "app config must include [execution] section".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(prefix: &str) -> PathBuf {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let dir = std::env::temp_dir().join(format!("{}-{}", prefix, ts));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_file(path: &Path, contents: &str) {
        fs::write(path, contents).unwrap();
    }

    #[test]
    fn run_config_requires_execution_section() {
        let dir = tmp_dir("astros-run-config");
        let app_path = dir.join("app.toml");
        let run_path = dir.join("run.toml");
        let profile_path = dir.join("profile.toml");
        let markets_path = dir.join("markets.json");
        let universe_path = dir.join("universe.toml");
        let strategy_path = dir.join("strategy.toml");
        let plan_path = dir.join("plan.toml");
        let risk_path = dir.join("risk.toml");

        write_file(
            &app_path,
            r#"
            [network]
            rest_base_url = "https://api.example.com"
            ws_url = "wss://api.example.com/ws"
            accept_language = "en-US"

            [trading]
            pairs = ["ETH-USD"]
            account_symbols = ["USD"]
            position_type = 3
            leverage = 5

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
            "#,
        );

        write_file(&profile_path, "name = \"profile\"");
        write_file(&universe_path, "name = \"universe\"");
        write_file(&strategy_path, "name = \"strategy\"");
        write_file(&plan_path, "name = \"plan\"");
        write_file(&risk_path, "name = \"risk\"");
        write_file(&markets_path, "{}");

        write_file(
            &run_path,
            &format!(
                r#"
                mode = "dry_run"
                requires_env = "ASTROS_LIVE_OK"

                [include]
                app = "{}"
                profile = "{}"
                markets = "{}"
                universe = "{}"
                strategy = "{}"
                plan = "{}"
                risk = "{}"
                "#,
                app_path.display(),
                profile_path.display(),
                markets_path.display(),
                universe_path.display(),
                strategy_path.display(),
                plan_path.display(),
                risk_path.display(),
            ),
        );

        let err = RunConfigBundle::load(run_path.to_str().unwrap()).unwrap_err();
        assert!(format!("{}", err).contains("[execution]"));
    }
}
