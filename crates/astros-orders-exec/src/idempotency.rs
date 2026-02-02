//! Idempotency and ID generation.

use astros_types::{ClientOrderId, ExecutionId, IntentId};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub struct IdempotencyKeyGen {
    prefix: String,
    counter: AtomicU64,
}

impl IdempotencyKeyGen {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            counter: AtomicU64::new(0),
        }
    }

    pub fn next_client_order_id(&self) -> ClientOrderId {
        let ts = now_ms();
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        ClientOrderId::new(format!("{}-cid-{}-{}", self.prefix, ts, n))
    }

    pub fn next_intent_id(&self) -> IntentId {
        let ts = now_ms();
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        IntentId::new(format!("{}-intent-{}-{}", self.prefix, ts, n))
    }

    pub fn next_execution_id(&self) -> ExecutionId {
        let ts = now_ms();
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        ExecutionId::new(format!("{}-exec-{}-{}", self.prefix, ts, n))
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
