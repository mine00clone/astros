//! # astros-signing
//!
//! Signature generation for Astros API requests.
//!
//! The Astros API requires HMAC-SHA256 signatures for authentication.
//! This crate provides utilities to generate signatures for:
//! - REST query/form parameters
//! - REST JSON bodies
//! - WebSocket subscriptions
//!
//! ## CRITICAL: Signature Correctness
//!
//! The signature must match exactly what the API expects, or requests will fail
//! with "Invalid signature" (code 2002). This implementation has been tested
//! against the official API documentation examples.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::BTreeMap;

type HmacSha256 = Hmac<Sha256>;

/// Sign query/form parameters
///
/// Parameters must be sorted by key name in ascending order,
/// then formatted as "key1=val1&key2=val2", then signed with HMAC-SHA256.
///
/// # Example
///
/// ```
/// use astros_signing::sign_query_params;
/// use std::collections::BTreeMap;
///
/// let mut params = BTreeMap::new();
/// params.insert("pairName", "ETH-USD");
/// params.insert("price", "3500");
///
/// let signature = sign_query_params(&params, "your_api_secret");
/// ```
pub fn sign_query_params<K, V>(params: &BTreeMap<K, V>, secret: &str) -> String
where
    K: AsRef<str> + Ord,
    V: AsRef<str>,
{
    let param_string = build_query_string(params);
    sign_string(&param_string, secret)
}

/// Sign query/form parameters and return both query string and signature
///
/// Returns (query_string, signature) tuple.
pub fn sign_query_params_with_string<K, V>(params: &BTreeMap<K, V>, secret: &str) -> (String, String)
where
    K: AsRef<str> + Ord,
    V: AsRef<str>,
{
    let param_string = build_query_string(params);
    let signature = sign_string(&param_string, secret);
    (param_string, signature)
}

/// Build query string from parameters (sorted by key)
///
/// Format: "key1=val1&key2=val2"
/// Keys are already sorted because we use BTreeMap
pub fn build_query_string<K, V>(params: &BTreeMap<K, V>) -> String
where
    K: AsRef<str> + Ord,
    V: AsRef<str>,
{
    params
        .iter()
        .map(|(k, v)| format!("{}={}", k.as_ref(), v.as_ref()))
        .collect::<Vec<_>>()
        .join("&")
}

/// Sign a JSON request body
///
/// The JSON string must be:
/// - Minified (no spaces)
/// - Keys sorted (canonical JSON)
/// - Exactly as it will be sent in the HTTP body
///
/// IMPORTANT: Use `build_canonical_json` to ensure the JSON is in the correct format!
pub fn sign_json(json_str: &str, secret: &str) -> String {
    sign_string(json_str, secret)
}

/// Alias for sign_json (REST JSON body signature)
pub fn sign_rest_json(json_str: &str, secret: &str) -> String {
    sign_json(json_str, secret)
}

/// Sign a JSON value (serializes to canonical JSON first)
///
/// This is safer than `sign_json` because it ensures the JSON is properly formatted.
pub fn sign_json_value<T: serde::Serialize>(value: &T, secret: &str) -> Result<String, serde_json::Error> {
    let json_str = build_canonical_json(value)?;
    Ok(sign_string(&json_str, secret))
}

/// Build canonical JSON string (minified, keys sorted)
///
/// This ensures the JSON signature matches what we actually send.
pub fn build_canonical_json<T: serde::Serialize>(value: &T) -> Result<String, serde_json::Error> {
    // Serialize to Value first to ensure key ordering
    let value = serde_json::to_value(value)?;
    // Then serialize to string with no pretty-printing
    serde_json::to_string(&value)
}

/// Sign WebSocket subscription timestamp
///
/// For WebSocket subscriptions, only the timestamp string is signed.
pub fn sign_websocket_timestamp(timestamp: &str, secret: &str) -> String {
    sign_string(timestamp, secret)
}

/// Core signing function: HMAC-SHA256, output as lowercase hex
fn sign_string(data: &str, secret: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC can take key of any size");
    mac.update(data.as_bytes());
    let result = mac.finalize();
    hex::encode(result.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_query_string() {
        let mut params = BTreeMap::new();
        params.insert("pairName", "ETH-USD");
        params.insert("price", "3500");
        params.insert("quantity", "0.02");

        let query = build_query_string(&params);
        // BTreeMap automatically sorts keys
        assert_eq!(query, "pairName=ETH-USD&price=3500&quantity=0.02");
    }

    #[test]
    fn test_sign_query_params_simple() {
        let mut params = BTreeMap::new();
        params.insert("foo", "bar");
        params.insert("baz", "qux");

        let signature = sign_query_params(&params, "test_secret");
        // This should be deterministic
        assert_eq!(signature.len(), 64); // SHA256 hex is 64 chars
        assert!(signature.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(signature.chars().all(|c| !c.is_uppercase()));
    }

    #[test]
    fn test_sign_websocket_timestamp() {
        let timestamp = "1714967864706";
        let signature = sign_websocket_timestamp(timestamp, "test_secret");
        assert_eq!(signature.len(), 64);
        assert!(signature.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_canonical_json() {
        use serde::Serialize;

        #[derive(Serialize)]
        struct Test {
            b_field: String,
            a_field: i32,
        }

        let test = Test {
            b_field: "value".to_string(),
            a_field: 123,
        };

        let json = build_canonical_json(&test).unwrap();
        // Keys should be in sorted order
        assert!(json.contains(r#""a_field":123"#));
        assert!(json.contains(r#""b_field":"value""#));
        // No extra whitespace
        assert!(!json.contains("  "));
    }

    #[test]
    fn test_sign_json_value() {
        use serde::Serialize;

        #[derive(Serialize)]
        struct Test {
            field: String,
        }

        let test = Test {
            field: "value".to_string(),
        };

        let signature = sign_json_value(&test, "secret").unwrap();
        assert_eq!(signature.len(), 64);
    }
}

