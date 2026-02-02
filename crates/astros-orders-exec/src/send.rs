//! REST send step.

use crate::types::{NormalizedOrder, SendOutput};
use astros_error::Result;
use astros_rest::AstrosRestClient;

pub async fn send_order(rest: &AstrosRestClient, order: &NormalizedOrder) -> Result<SendOutput> {
    let request = order.to_create_order_request(rest.timestamp_ms());
    let ack = rest.create_order(request.clone()).await?;
    Ok(SendOutput { request, ack })
}
