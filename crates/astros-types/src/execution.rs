//! Execution model for executor output and audit trail.

use crate::intent::{IntentId, PlanId};
use crate::orders::{CreateOrderRequest, CreateOrderResponse, QueryOrderResponse};
use crate::primitives::ClientOrderId;
use crate::websocket::EntrustEvent;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExecutionId(pub String);

impl ExecutionId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Pending,
    Sent,
    Active,
    Filled,
    PartiallyFilled,
    Canceled,
    Expired,
    Failed,
    TimedOut,
}

impl ExecutionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExecutionStatus::Pending => "pending",
            ExecutionStatus::Sent => "sent",
            ExecutionStatus::Active => "active",
            ExecutionStatus::Filled => "filled",
            ExecutionStatus::PartiallyFilled => "partially_filled",
            ExecutionStatus::Canceled => "canceled",
            ExecutionStatus::Expired => "expired",
            ExecutionStatus::Failed => "failed",
            ExecutionStatus::TimedOut => "timed_out",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ExecutionTimestamps {
    pub created_at_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ack_at_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_at_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Execution {
    pub execution_id: ExecutionId,
    pub intent_id: IntentId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<PlanId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<ClientOrderId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalized_order: Option<CreateOrderRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rest_ack: Option<CreateOrderResponse>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ws_events: Vec<EntrustEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fallback_rest_queries: Vec<QueryOrderResponse>,
    pub status: ExecutionStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub timestamps: ExecutionTimestamps,
}
