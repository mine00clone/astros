//! Orders execution pipeline (Normalize -> Send -> Confirm).

mod confirm;
mod idempotency;
mod normalize;
mod send;
mod types;

use astros_error::{AstrosError, Result};
use astros_market::MarketSpecStore;
use astros_rest::AstrosRestClient;
use astros_store::AstrosStore;
use astros_types::{Execution, ExecutionStatus, Intent};
use astros_ws::WsEvent;
use confirm::confirm_order;
use idempotency::IdempotencyKeyGen;
use normalize::normalize_intent;
use send::send_order;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
pub use types::{ConfirmOutput, ExecutorConfig, NormalizedOrder};

pub struct OrdersExecutor {
    rest: Arc<AstrosRestClient>,
    ws_events: mpsc::Receiver<WsEvent>,
    market_specs: Arc<dyn MarketSpecStore>,
    store: Arc<AstrosStore>,
    config: ExecutorConfig,
    ids: IdempotencyKeyGen,
}

impl OrdersExecutor {
    pub fn new(
        rest: Arc<AstrosRestClient>,
        ws_events: mpsc::Receiver<WsEvent>,
        market_specs: Arc<dyn MarketSpecStore>,
        store: Arc<AstrosStore>,
        config: ExecutorConfig,
    ) -> Self {
        let ids = IdempotencyKeyGen::new(config.client_order_id_prefix.clone());
        Self {
            rest,
            ws_events,
            market_specs,
            store,
            config,
            ids,
        }
    }

    pub async fn execute_intent(&mut self, intent: Intent) -> Result<Execution> {
        if intent.intent_id.as_str().is_empty() {
            return Err(AstrosError::InvalidRequest(
                "intent_id must be set".to_string(),
            ));
        }

        let created_at_ms = now_ms();
        let mut execution = types::init_execution(&intent, created_at_ms);
        execution.execution_id = self.ids.next_execution_id();

        self.store.insert_intent(&intent).await?;

        let market_spec = match self.market_specs.get(&intent.pair) {
            Ok(spec) => spec,
            Err(err) => {
                self.finalize_failed_execution(&mut execution, ExecutionStatus::Failed, err.to_string())
                    .await?;
                return Err(err);
            }
        };

        let normalized = match normalize_intent(&intent, &market_spec, &self.config, &self.ids) {
            Ok(value) => value,
            Err(err) => {
                self.finalize_failed_execution(&mut execution, ExecutionStatus::Failed, err.to_string())
                    .await?;
                return Err(err);
            }
        };

        let send_output = match send_order(&self.rest, &normalized).await {
            Ok(value) => value,
            Err(err) => {
                self.finalize_failed_execution(&mut execution, ExecutionStatus::Failed, err.to_string())
                    .await?;
                return Err(err);
            }
        };

        execution.client_order_id = Some(normalized.client_order_id.clone());
        execution.normalized_order = Some(send_output.request.clone());
        execution.rest_ack = Some(send_output.ack.clone());
        execution.status = ExecutionStatus::Sent;
        execution.timestamps.ack_at_ms = Some(now_ms());

        let confirm_output = match confirm_order(
            &self.rest,
            &mut self.ws_events,
            &send_output.ack,
            &self.config,
        )
        .await
        {
            Ok(value) => value,
            Err(err) => {
                self.finalize_failed_execution(&mut execution, ExecutionStatus::Failed, err.to_string())
                    .await?;
                return Err(err);
            }
        };

        execution.ws_events = confirm_output.ws_events;
        execution.fallback_rest_queries = confirm_output.fallback_queries;
        execution.status = confirm_output.status;
        execution.timestamps.confirmed_at_ms = Some(now_ms());
        execution.timestamps.finished_at_ms = Some(now_ms());

        self.store.insert_execution(&execution).await?;

        if is_failure_status(execution.status) {
            let status = execution.status;
            let message = format!("execution finished with status={}", status.as_str());
            self.finalize_failed_execution(&mut execution, status, message)
                .await?;
            return Err(AstrosError::InvalidRequest(format!(
                "execution finished with status={}",
                status.as_str()
            )));
        }

        Ok(execution)
    }

    async fn finalize_failed_execution(
        &self,
        execution: &mut Execution,
        status: ExecutionStatus,
        message: String,
    ) -> Result<()> {
        execution.status = status;
        execution.error_message = Some(message);
        execution.timestamps.finished_at_ms = Some(now_ms());
        let _ = self.store.insert_execution(execution).await;
        Ok(())
    }
}

fn is_failure_status(status: ExecutionStatus) -> bool {
    matches!(
        status,
        ExecutionStatus::Canceled | ExecutionStatus::Expired | ExecutionStatus::TimedOut | ExecutionStatus::Failed
    )
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
