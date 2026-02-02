//! Plan model for grouping intents.

use crate::intent::{Intent, PlanId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Plan {
    pub plan_id: PlanId,
    pub intents: Vec<Intent>,
    pub created_at_ms: i64,
}
