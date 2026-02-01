//! Types for private query endpoints (raw or minimally typed).

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserLeverResponse {
    pub contract_pair_id: i64,
    pub position_type: i32,
    pub lever: i32,
}

pub type PositionListResponse = Vec<JsonValue>;
pub type MatchPairListResponse = Vec<JsonValue>;
pub type MakerEarningsResponse = JsonValue;
pub type MakerEarningsTradeResponse = Vec<JsonValue>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_lever_deserialize() {
        let json = r#"{"contractPairId":2,"positionType":3,"lever":10}"#;
        let value: UserLeverResponse = serde_json::from_str(json).unwrap();
        assert_eq!(value.contract_pair_id, 2);
        assert_eq!(value.position_type, 3);
        assert_eq!(value.lever, 10);
    }
}
