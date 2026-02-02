//! Confirm step: ACK + WS order updates.

use crate::types::{ConfirmOutput, ExecutorConfig};
use astros_error::{AstrosError, Result};
use astros_rest::AstrosRestClient;
use astros_types::{ChangeType, CreateOrderResponse, OrderStatus, QueryOrderRequest};
use astros_ws::WsEvent;
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration, Instant};

pub async fn confirm_order(
    rest: &AstrosRestClient,
    ws_events: &mut mpsc::Receiver<WsEvent>,
    ack: &CreateOrderResponse,
    config: &ExecutorConfig,
) -> Result<ConfirmOutput> {
    let deadline = Instant::now() + Duration::from_millis(config.confirm_timeout_ms);
    let mut ws_events_collected = Vec::new();

    let mut status = None;

    let wait = async {
        while let Some(event) = ws_events.recv().await {
            if let WsEvent::Entrust(entrust) = event {
                let matches = entrust.entrust_id == ack.entrust_id
                    || entrust.client_order_id == ack.client_order_id;

                if matches {
                    ws_events_collected.push(entrust.clone());

                    match entrust.change_type {
                        ChangeType::Canceled => {
                            status = Some(astros_types::ExecutionStatus::Canceled);
                            break;
                        }
                        ChangeType::Expired => {
                            status = Some(astros_types::ExecutionStatus::Expired);
                            break;
                        }
                        ChangeType::New => {
                            status = Some(astros_types::ExecutionStatus::Active);
                            break;
                        }
                        ChangeType::Trade => {
                            if entrust.deal_quantity >= entrust.quantity {
                                status = Some(astros_types::ExecutionStatus::Filled);
                                break;
                            }
                        }
                    }
                }
            }

            if Instant::now() >= deadline {
                break;
            }
        }
    };

    let timed = timeout(Duration::from_millis(config.confirm_timeout_ms), wait).await;
    let mut fallback_queries = Vec::new();

    if timed.is_err() || status.is_none() {
        if !config.fallback_enabled {
            return Err(AstrosError::Timeout {
                timeout_ms: config.confirm_timeout_ms,
            });
        }

        let request = QueryOrderRequest {
            entrust_id: ack.entrust_id,
            timestamp: Some(rest.timestamp_ms()),
        };

        match rest.query_order(request).await {
            Ok(resp) => {
                fallback_queries.push(resp);
                if let Some(last) = fallback_queries.last() {
                    status = Some(map_order_status(last.status));
                }
            }
            Err(err) => {
                return Err(AstrosError::InvalidRequest(format!(
                    "confirm timeout and fallback query failed: {}",
                    err
                )));
            }
        }
    }

    Ok(ConfirmOutput {
        ws_events: ws_events_collected,
        fallback_queries,
        status: status.unwrap_or(astros_types::ExecutionStatus::TimedOut),
    })
}

fn map_order_status(status: OrderStatus) -> astros_types::ExecutionStatus {
    match status {
        OrderStatus::New | OrderStatus::Active => astros_types::ExecutionStatus::Active,
        OrderStatus::Filled => astros_types::ExecutionStatus::Filled,
        OrderStatus::PartiallyFilled => astros_types::ExecutionStatus::PartiallyFilled,
        OrderStatus::Canceled => astros_types::ExecutionStatus::Canceled,
        OrderStatus::Expired => astros_types::ExecutionStatus::Expired,
        OrderStatus::Canceling => astros_types::ExecutionStatus::Active,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use astros_types::OrderStatus;

    #[test]
    fn map_order_status_active_like() {
        assert_eq!(
            map_order_status(OrderStatus::New),
            astros_types::ExecutionStatus::Active
        );
        assert_eq!(
            map_order_status(OrderStatus::Active),
            astros_types::ExecutionStatus::Active
        );
        assert_eq!(
            map_order_status(OrderStatus::Canceling),
            astros_types::ExecutionStatus::Active
        );
    }

    #[test]
    fn map_order_status_terminal() {
        assert_eq!(
            map_order_status(OrderStatus::Filled),
            astros_types::ExecutionStatus::Filled
        );
        assert_eq!(
            map_order_status(OrderStatus::PartiallyFilled),
            astros_types::ExecutionStatus::PartiallyFilled
        );
        assert_eq!(
            map_order_status(OrderStatus::Canceled),
            astros_types::ExecutionStatus::Canceled
        );
        assert_eq!(
            map_order_status(OrderStatus::Expired),
            astros_types::ExecutionStatus::Expired
        );
    }
}
