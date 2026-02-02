//! MarketSpec storage helpers.

use astros_error::{AstrosError, Result};
use astros_types::{MarketSpec, PairName};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub trait MarketSpecStore: Send + Sync {
    fn get(&self, pair: &PairName) -> Result<MarketSpec>;
    fn list(&self) -> Vec<PairName>;
}

#[derive(Debug, Clone)]
pub struct InMemoryMarketSpecStore {
    specs: HashMap<PairName, MarketSpec>,
}

impl InMemoryMarketSpecStore {
    pub fn new(specs: Vec<MarketSpec>) -> Self {
        let mut map = HashMap::new();
        for spec in specs {
            map.insert(spec.pair.clone(), spec);
        }
        Self { specs: map }
    }
}

impl MarketSpecStore for InMemoryMarketSpecStore {
    fn get(&self, pair: &PairName) -> Result<MarketSpec> {
        self.specs
            .get(pair)
            .cloned()
            .ok_or_else(|| AstrosError::Config(format!("MarketSpec not found for {}", pair.as_str())))
    }

    fn list(&self) -> Vec<PairName> {
        self.specs.keys().cloned().collect()
    }
}

#[derive(Debug, Deserialize)]
struct MarketSpecSnapshot {
    specs: Vec<MarketSpec>,
}

#[derive(Debug, Clone)]
pub struct SnapshotMarketSpecStore {
    specs: HashMap<PairName, MarketSpec>,
}

impl SnapshotMarketSpecStore {
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self> {
        let raw = fs::read_to_string(&path)
            .map_err(|e| AstrosError::Config(format!("read snapshot: {}", e)))?;

        let specs: Vec<MarketSpec> = match serde_json::from_str(&raw) {
            Ok(list) => list,
            Err(_) => {
                let snapshot: MarketSpecSnapshot = serde_json::from_str(&raw)
                    .map_err(|e| AstrosError::Config(format!("parse snapshot: {}", e)))?;
                snapshot.specs
            }
        };

        Ok(Self {
            specs: specs.into_iter().map(|spec| (spec.pair.clone(), spec)).collect(),
        })
    }
}

impl MarketSpecStore for SnapshotMarketSpecStore {
    fn get(&self, pair: &PairName) -> Result<MarketSpec> {
        self.specs
            .get(pair)
            .cloned()
            .ok_or_else(|| AstrosError::Config(format!("MarketSpec not found for {}", pair.as_str())))
    }

    fn list(&self) -> Vec<PairName> {
        self.specs.keys().cloned().collect()
    }
}
