//! Enumerations for order types, statuses, and other categorical values.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Order match type (time-in-force)
///
/// API values:
/// - 1 = GTC (Good-Till-Cancel)
/// - 2 = IOC (Immediate-Or-Cancel)
/// - 3 = FOK (Fill-Or-Kill)
/// - 4 = POST_ONLY
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchType {
    #[serde(alias = "1")]
    Gtc = 1,
    #[serde(alias = "2")]
    Ioc = 2,
    #[serde(alias = "3")]
    Fok = 3,
    #[serde(alias = "4")]
    PostOnly = 4,
}

impl MatchType {
    pub fn as_i32(&self) -> i32 {
        *self as i32
    }

    pub fn from_i32(val: i32) -> Option<Self> {
        match val {
            1 => Some(Self::Gtc),
            2 => Some(Self::Ioc),
            3 => Some(Self::Fok),
            4 => Some(Self::PostOnly),
            _ => None,
        }
    }
}

impl fmt::Display for MatchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gtc => write!(f, "GTC"),
            Self::Ioc => write!(f, "IOC"),
            Self::Fok => write!(f, "FOK"),
            Self::PostOnly => write!(f, "POST_ONLY"),
        }
    }
}

/// Order side / Direction
///
/// API uses both "LONG"/"SHORT" strings and boolean `isLong` flag
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Direction {
    Long,
    Short,
}

impl Direction {
    pub fn is_long(&self) -> bool {
        matches!(self, Self::Long)
    }

    pub fn is_short(&self) -> bool {
        matches!(self, Self::Short)
    }

    pub fn from_bool(is_long: bool) -> Self {
        if is_long {
            Self::Long
        } else {
            Self::Short
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Long => write!(f, "LONG"),
            Self::Short => write!(f, "SHORT"),
        }
    }
}

impl From<bool> for Direction {
    fn from(is_long: bool) -> Self {
        Self::from_bool(is_long)
    }
}

/// Order status
///
/// Based on API documentation:
/// - 0 = new (just created)
/// - 1 = active (in order book)
/// - 2 = filled (completely filled)
/// - 3 = canceled
/// - 4 = expired
/// - 5 = partially filled (then canceled/expired)
///
/// We also add internal states:
/// - Canceling (cancel requested but not confirmed)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum OrderStatus {
    New = 0,
    Active = 1,
    Filled = 2,
    Canceled = 3,
    Expired = 4,
    PartiallyFilled = 5,
    /// Internal state: cancel requested but not yet confirmed
    Canceling = 99,
}

impl<'de> serde::Deserialize<'de> for OrderStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de;

        #[derive(serde::Deserialize)]
        #[serde(untagged)]
        enum IntOrString {
            Int(i32),
            String(String),
        }

        match IntOrString::deserialize(deserializer)? {
            IntOrString::Int(i) => Self::from_i32(i)
                .ok_or_else(|| de::Error::custom(format!("Invalid OrderStatus value: {}", i))),
            IntOrString::String(s) => match s.to_uppercase().as_str() {
                "NEW" => Ok(Self::New),
                "ACTIVE" => Ok(Self::Active),
                "FILLED" => Ok(Self::Filled),
                "CANCELED" => Ok(Self::Canceled),
                "EXPIRED" => Ok(Self::Expired),
                "PARTIALLY_FILLED" => Ok(Self::PartiallyFilled),
                _ => {
                    // Try parsing as number string
                    if let Ok(i) = s.parse::<i32>() {
                        Self::from_i32(i).ok_or_else(|| {
                            de::Error::custom(format!("Invalid OrderStatus value: {}", i))
                        })
                    } else {
                        Err(de::Error::custom(format!("Invalid OrderStatus: {}", s)))
                    }
                }
            },
        }
    }
}

impl OrderStatus {
    pub fn as_i32(&self) -> i32 {
        *self as i32
    }

    pub fn from_i32(val: i32) -> Option<Self> {
        match val {
            0 => Some(Self::New),
            1 => Some(Self::Active),
            2 => Some(Self::Filled),
            3 => Some(Self::Canceled),
            4 => Some(Self::Expired),
            5 => Some(Self::PartiallyFilled),
            _ => None,
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self, Self::New | Self::Active | Self::Canceling)
    }

    pub fn is_closed(&self) -> bool {
        matches!(
            self,
            Self::Filled | Self::Canceled | Self::Expired | Self::PartiallyFilled
        )
    }

    pub fn is_filled(&self) -> bool {
        matches!(self, Self::Filled)
    }

    pub fn is_canceled(&self) -> bool {
        matches!(self, Self::Canceled | Self::PartiallyFilled)
    }
}

impl fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::New => write!(f, "NEW"),
            Self::Active => write!(f, "ACTIVE"),
            Self::Filled => write!(f, "FILLED"),
            Self::Canceled => write!(f, "CANCELED"),
            Self::Expired => write!(f, "EXPIRED"),
            Self::PartiallyFilled => write!(f, "PARTIALLY_FILLED"),
            Self::Canceling => write!(f, "CANCELING"),
        }
    }
}

/// Position type
///
/// API values:
/// - 3 = one-way isolated
/// - 4 = one-way cross
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PositionType {
    #[serde(rename = "3")]
    OneWayIsolated = 3,
    #[serde(rename = "4")]
    OneWayCross = 4,
}

impl PositionType {
    pub fn as_i32(&self) -> i32 {
        *self as i32
    }

    pub fn from_i32(val: i32) -> Option<Self> {
        match val {
            3 => Some(Self::OneWayIsolated),
            4 => Some(Self::OneWayCross),
            _ => None,
        }
    }
}

impl fmt::Display for PositionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneWayIsolated => write!(f, "ONE_WAY_ISOLATED"),
            Self::OneWayCross => write!(f, "ONE_WAY_CROSS"),
        }
    }
}

/// Trigger type for conditional orders
///
/// - 0 = no trigger (normal order)
/// - 1 = trigger by current price
/// - 2 = trigger by mark price
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriggerType {
    #[serde(rename = "0")]
    None = 0,
    #[serde(rename = "1")]
    CurrentPrice = 1,
    #[serde(rename = "2")]
    MarkPrice = 2,
}

impl TriggerType {
    pub fn as_i32(&self) -> i32 {
        *self as i32
    }

    pub fn from_i32(val: i32) -> Option<Self> {
        match val {
            0 => Some(Self::None),
            1 => Some(Self::CurrentPrice),
            2 => Some(Self::MarkPrice),
            _ => None,
        }
    }
}

impl fmt::Display for TriggerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "NONE"),
            Self::CurrentPrice => write!(f, "CURRENT_PRICE"),
            Self::MarkPrice => write!(f, "MARK_PRICE"),
        }
    }
}

/// WebSocket event change type (for api_entrust events)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChangeType {
    New,
    Trade,
    Canceled,
    Expired,
}

impl fmt::Display for ChangeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::New => write!(f, "NEW"),
            Self::Trade => write!(f, "TRADE"),
            Self::Canceled => write!(f, "CANCELED"),
            Self::Expired => write!(f, "EXPIRED"),
        }
    }
}

/// Astros API error codes
///
/// Based on observed API responses and documentation:
/// - 200 = Success
/// - 2001 = Timestamp expired (request too old)
/// - 2002 = API key not approved yet
/// - 2003 = Invalid signature
/// - 4028 = User does not exist (wallet not registered on Astros.ag)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AstrosErrorCode {
    /// Success (200)
    Success,
    /// Timestamp expired (2001)
    TimestampExpired,
    /// API key not yet approved (2002)
    ApiKeyNotApproved,
    /// Invalid signature (2003)
    InvalidSignature,
    /// User does not exist (4028)
    UserNotExist,
    /// Unknown error code
    Unknown(i32),
}

impl AstrosErrorCode {
    pub fn from_i32(code: i32) -> Self {
        match code {
            200 => Self::Success,
            2001 => Self::TimestampExpired,
            2002 => Self::ApiKeyNotApproved,
            2003 => Self::InvalidSignature,
            4028 => Self::UserNotExist,
            other => Self::Unknown(other),
        }
    }

    pub fn as_i32(&self) -> i32 {
        match self {
            Self::Success => 200,
            Self::TimestampExpired => 2001,
            Self::ApiKeyNotApproved => 2002,
            Self::InvalidSignature => 2003,
            Self::UserNotExist => 4028,
            Self::Unknown(code) => *code,
        }
    }

    pub fn code(&self) -> i32 {
        self.as_i32()
    }

    pub fn is_success(&self) -> bool {
        matches!(self, Self::Success)
    }

    pub fn is_error(&self) -> bool {
        !self.is_success()
    }

    /// Get a user-friendly error description
    pub fn description(&self) -> &'static str {
        match self {
            Self::Success => "Success",
            Self::TimestampExpired => "Timestamp expired - request is too old or system clock is out of sync",
            Self::ApiKeyNotApproved => "API key not yet approved - keys require 1-2 business days for review",
            Self::InvalidSignature => "Invalid signature - check your API secret or wallet private key",
            Self::UserNotExist => "User does not exist - wallet must be registered on https://astros.ag first",
            Self::Unknown(_) => "Unknown error",
        }
    }
}

impl fmt::Display for AstrosErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success => write!(f, "SUCCESS (200)"),
            Self::TimestampExpired => write!(f, "TIMESTAMP_EXPIRED (2001)"),
            Self::ApiKeyNotApproved => write!(f, "API_KEY_NOT_APPROVED (2002)"),
            Self::InvalidSignature => write!(f, "INVALID_SIGNATURE (2003)"),
            Self::UserNotExist => write!(f, "USER_NOT_EXIST (4028)"),
            Self::Unknown(code) => write!(f, "UNKNOWN ({})", code),
        }
    }
}

impl Serialize for AstrosErrorCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_i32(self.as_i32())
    }
}

impl<'de> Deserialize<'de> for AstrosErrorCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let code = i32::deserialize(deserializer)?;
        Ok(Self::from_i32(code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_type_conversion() {
        assert_eq!(MatchType::from_i32(1), Some(MatchType::Gtc));
        assert_eq!(MatchType::from_i32(2), Some(MatchType::Ioc));
        assert_eq!(MatchType::from_i32(3), Some(MatchType::Fok));
        assert_eq!(MatchType::from_i32(4), Some(MatchType::PostOnly));
        assert_eq!(MatchType::from_i32(99), None);
    }

    #[test]
    fn test_direction() {
        assert!(Direction::Long.is_long());
        assert!(!Direction::Long.is_short());
        assert!(Direction::Short.is_short());
        assert!(!Direction::Short.is_long());

        assert_eq!(Direction::from_bool(true), Direction::Long);
        assert_eq!(Direction::from_bool(false), Direction::Short);
    }

    #[test]
    fn test_order_status() {
        assert!(OrderStatus::New.is_open());
        assert!(OrderStatus::Active.is_open());
        assert!(!OrderStatus::Filled.is_open());
        assert!(OrderStatus::Filled.is_closed());
        assert!(OrderStatus::Filled.is_filled());
    }

    #[test]
    fn test_order_status_serde() {
        // Test numeric deserialization
        let status: OrderStatus = serde_json::from_str("0").unwrap();
        assert_eq!(status, OrderStatus::New);

        let status: OrderStatus = serde_json::from_str("2").unwrap();
        assert_eq!(status, OrderStatus::Filled);
    }
}
