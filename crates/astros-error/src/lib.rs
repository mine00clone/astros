//! # astros-error
//!
//! Unified error handling for Astros API client.
//!
//! This crate provides a comprehensive error type that covers all possible
//! failure modes when interacting with the Astros Perpetual API.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Result type alias using AstrosError
pub type Result<T> = std::result::Result<T, AstrosError>;

/// Main error type for Astros API operations
#[derive(Debug, thiserror::Error)]
pub enum AstrosError {
    /// API error returned by the server
    #[error("API error {code}: {message}")]
    Api {
        code: i32,
        message: String,
        details: Option<ApiErrorDetails>,
    },

    /// WebSocket connection error
    #[error("WebSocket error: {0}")]
    WebSocket(String),

    /// WebSocket subscription error
    #[error("WebSocket subscription error: {0}")]
    Subscription(String),

    /// Signature generation error
    #[error("Signature error: {0}")]
    Signature(String),

    /// Timestamp expired (server rejected due to time window)
    #[error("Timestamp expired: request too old or clock skew detected")]
    TimestampExpired,

    /// Rate limit exceeded
    #[error("Rate limit exceeded: {0}")]
    RateLimit(String),

    /// HTTP client error
    #[error("HTTP client error: {0}")]
    Http(String),

    /// Serialization/deserialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Invalid request parameters
    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    /// Network timeout
    #[error("Request timeout after {timeout_ms}ms")]
    Timeout { timeout_ms: u64 },

    /// Database error
    #[error("Database error: {0}")]
    Database(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Authentication error (missing or invalid API keys)
    #[error("Authentication error: {0}")]
    Auth(String),

    /// Internal/unexpected error
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Additional details for API errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorDetails {
    pub sid: Option<String>,
    pub data: Option<serde_json::Value>,
}

/// Standard API error response from Astros
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    pub error: bool,
    pub code: i32,
    pub msg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl AstrosError {
    /// Create an API error from response
    pub fn from_api_response(response: ApiErrorResponse) -> Self {
        let details = if response.sid.is_some() || response.data.is_some() {
            Some(ApiErrorDetails {
                sid: response.sid,
                data: response.data,
            })
        } else {
            None
        };

        Self::Api {
            code: response.code,
            message: response.msg,
            details,
        }
    }

    /// Create an API error with code and message
    pub fn api(code: i32, message: impl Into<String>) -> Self {
        Self::Api {
            code,
            message: message.into(),
            details: None,
        }
    }

    /// Check if this error is retryable
    ///
    /// Retryable errors include:
    /// - Rate limits (2008)
    /// - Server updating (2329)
    /// - Network timeouts
    /// - Temporary connection issues
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Api { code, .. } => {
                matches!(
                    code,
                    2008 | // Rate limit
                    2329 | // Server updating
                    1005 | // System busy
                    5000..=5999 // Server errors
                )
            }
            Self::Timeout { .. } => true,
            Self::WebSocket(_) => true,
            Self::Http(_) => true,
            _ => false,
        }
    }

    /// Check if this error is a rate limit error
    pub fn is_rate_limit(&self) -> bool {
        matches!(self, Self::Api { code: 2008, .. } | Self::RateLimit(_))
    }

    /// Check if this error is a timestamp expiry error
    pub fn is_timestamp_expired(&self) -> bool {
        matches!(
            self,
            Self::TimestampExpired | Self::Api { code: 2004, .. } // TIMESTAMP_HAS_EXPIRED
        )
    }

    /// Check if this error is an authentication error
    pub fn is_auth_error(&self) -> bool {
        matches!(
            self,
            Self::Auth(_) | Self::Api { code: 2001 | 2002 | 2003, .. }
        )
    }

    /// Check if server is updating (maintenance)
    pub fn is_server_updating(&self) -> bool {
        matches!(self, Self::Api { code: 2329, .. })
    }

    /// Get the error code if this is an API error
    pub fn api_code(&self) -> Option<i32> {
        match self {
            Self::Api { code, .. } => Some(*code),
            _ => None,
        }
    }

    /// Get suggested retry delay in milliseconds
    pub fn retry_delay_ms(&self) -> Option<u64> {
        match self {
            Self::Api { code, .. } => match code {
                2008 => Some(1000), // Rate limit: wait 1s
                2329 => Some(5000), // Server updating: wait 5s
                1005 => Some(500),  // System busy: wait 500ms
                _ => None,
            },
            Self::RateLimit(_) => Some(1000),
            Self::Timeout { .. } => Some(500),
            _ => None,
        }
    }
}

// Conversions from common error types

impl From<serde_json::Error> for AstrosError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

/// Common API error codes from Astros documentation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiErrorCode {
    /// 200 - Success (not an error, but included for completeness)
    Success = 200,
    /// 1001 - Required parameter missing
    MissingParameter = 1001,
    /// 1002 - Invalid parameter
    InvalidParameter = 1002,
    /// 1005 - System busy
    SystemBusy = 1005,
    /// 2001 - API key not found
    ApiKeyNotFound = 2001,
    /// 2002 - Invalid signature
    InvalidSignature = 2002,
    /// 2003 - Insufficient permissions
    InsufficientPermissions = 2003,
    /// 2004 - Timestamp has expired
    TimestampExpired = 2004,
    /// 2008 - Rate limit exceeded
    RateLimitExceeded = 2008,
    /// 2329 - Server updating
    ServerUpdating = 2329,
    /// 3001 - Insufficient balance
    InsufficientBalance = 3001,
    /// 3002 - Order not found
    OrderNotFound = 3002,
    /// 4001 - Internal server error
    InternalServerError = 4001,
}

impl ApiErrorCode {
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            200 => Some(Self::Success),
            1001 => Some(Self::MissingParameter),
            1002 => Some(Self::InvalidParameter),
            1005 => Some(Self::SystemBusy),
            2001 => Some(Self::ApiKeyNotFound),
            2002 => Some(Self::InvalidSignature),
            2003 => Some(Self::InsufficientPermissions),
            2004 => Some(Self::TimestampExpired),
            2008 => Some(Self::RateLimitExceeded),
            2329 => Some(Self::ServerUpdating),
            3001 => Some(Self::InsufficientBalance),
            3002 => Some(Self::OrderNotFound),
            4001 => Some(Self::InternalServerError),
            _ => None,
        }
    }

    pub fn as_i32(&self) -> i32 {
        *self as i32
    }
}

impl fmt::Display for ApiErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success => write!(f, "Success"),
            Self::MissingParameter => write!(f, "Missing parameter"),
            Self::InvalidParameter => write!(f, "Invalid parameter"),
            Self::SystemBusy => write!(f, "System busy"),
            Self::ApiKeyNotFound => write!(f, "API key not found"),
            Self::InvalidSignature => write!(f, "Invalid signature"),
            Self::InsufficientPermissions => write!(f, "Insufficient permissions"),
            Self::TimestampExpired => write!(f, "Timestamp expired"),
            Self::RateLimitExceeded => write!(f, "Rate limit exceeded"),
            Self::ServerUpdating => write!(f, "Server updating"),
            Self::InsufficientBalance => write!(f, "Insufficient balance"),
            Self::OrderNotFound => write!(f, "Order not found"),
            Self::InternalServerError => write!(f, "Internal server error"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_error_creation() {
        let err = AstrosError::api(2008, "Rate limit exceeded");
        assert!(err.is_rate_limit());
        assert!(err.is_retryable());
        assert_eq!(err.api_code(), Some(2008));
        assert_eq!(err.retry_delay_ms(), Some(1000));
    }

    #[test]
    fn test_timestamp_expired() {
        let err = AstrosError::TimestampExpired;
        assert!(err.is_timestamp_expired());
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_server_updating() {
        let err = AstrosError::api(2329, "Server updating");
        assert!(err.is_server_updating());
        assert!(err.is_retryable());
        assert_eq!(err.retry_delay_ms(), Some(5000));
    }

    #[test]
    fn test_auth_error() {
        let err = AstrosError::api(2002, "Invalid signature");
        assert!(err.is_auth_error());
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_from_api_response() {
        let response = ApiErrorResponse {
            error: true,
            code: 3001,
            msg: "Insufficient balance".to_string(),
            sid: Some("req-123".to_string()),
            data: None,
        };

        let err = AstrosError::from_api_response(response);
        assert_eq!(err.api_code(), Some(3001));
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_api_error_code_enum() {
        assert_eq!(ApiErrorCode::from_code(2008), Some(ApiErrorCode::RateLimitExceeded));
        assert_eq!(ApiErrorCode::from_code(9999), None);
        assert_eq!(ApiErrorCode::RateLimitExceeded.as_i32(), 2008);
    }
}
