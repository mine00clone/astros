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
