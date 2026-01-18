//! Custom serde serializers/deserializers.
//!
//! The Astros API returns numeric values as strings (e.g., `"3500"`, `"0.02"`).
//! These helpers allow us to deserialize them directly into `Decimal` types.

use rust_decimal::Decimal;
use serde::{de, Deserialize, Deserializer, Serializer};
use std::str::FromStr;

/// Deserialize a string or number into Decimal
///
/// The API may return:
/// - `"3500"` (string)
/// - `3500` (number)
/// - `"0.02"` (string with decimals)
///
/// This helper handles all cases.
pub fn deserialize_decimal<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrNumber {
        String(String),
        Number(f64),
        Integer(i64),
    }

    match StringOrNumber::deserialize(deserializer)? {
        StringOrNumber::String(s) => {
            Decimal::from_str(&s).map_err(|e| de::Error::custom(format!("Invalid decimal string '{}': {}", s, e)))
        }
        StringOrNumber::Number(n) => {
            Decimal::try_from(n).map_err(|e| de::Error::custom(format!("Invalid decimal number {}: {}", n, e)))
        }
        StringOrNumber::Integer(n) => {
            Ok(Decimal::from(n))
        }
    }
}

/// Deserialize optional decimal (string or number)
pub fn deserialize_decimal_option<'de, D>(deserializer: D) -> Result<Option<Decimal>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrNumber {
        String(String),
        Number(f64),
        Integer(i64),
    }

    match Option::<StringOrNumber>::deserialize(deserializer)? {
        None => Ok(None),
        Some(StringOrNumber::String(s)) => {
            if s.is_empty() {
                Ok(None)
            } else {
                Decimal::from_str(&s)
                    .map(Some)
                    .map_err(|e| de::Error::custom(format!("Invalid decimal string '{}': {}", s, e)))
            }
        }
        Some(StringOrNumber::Number(n)) => Decimal::try_from(n)
            .map(Some)
            .map_err(|e| de::Error::custom(format!("Invalid decimal number {}: {}", n, e))),
        Some(StringOrNumber::Integer(n)) => Ok(Some(Decimal::from(n))),
    }
}

/// Serialize Decimal as string
pub fn serialize_decimal<S>(value: &Decimal, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&value.to_string())
}

/// Serialize Option<Decimal> as string
pub fn serialize_decimal_option<S>(value: &Option<Decimal>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match value {
        Some(d) => serializer.serialize_str(&d.to_string()),
        None => serializer.serialize_none(),
    }
}

/// Deserialize boolean from string ("true"/"false") or bool
pub fn deserialize_bool_flexible<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum BoolOrString {
        Bool(bool),
        String(String),
    }

    match BoolOrString::deserialize(deserializer)? {
        BoolOrString::Bool(b) => Ok(b),
        BoolOrString::String(s) => match s.to_lowercase().as_str() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(de::Error::custom(format!("Invalid boolean string: {}", s))),
        },
    }
}

/// Deserialize timestamp from i64 or string
pub fn deserialize_timestamp<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum IntOrString {
        Int(i64),
        String(String),
    }

    match IntOrString::deserialize(deserializer)? {
        IntOrString::Int(i) => Ok(i),
        IntOrString::String(s) => i64::from_str(&s)
            .map_err(|e| de::Error::custom(format!("Invalid timestamp string '{}': {}", s, e))),
    }
}

/// Deserialize optional timestamp
pub fn deserialize_timestamp_option<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum IntOrString {
        Int(i64),
        String(String),
    }

    match Option::<IntOrString>::deserialize(deserializer)? {
        None => Ok(None),
        Some(IntOrString::Int(i)) => Ok(Some(i)),
        Some(IntOrString::String(s)) => {
            if s.is_empty() {
                Ok(None)
            } else {
                i64::from_str(&s)
                    .map(Some)
                    .map_err(|e| de::Error::custom(format!("Invalid timestamp string '{}': {}", s, e)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[test]
    fn test_deserialize_decimal_from_string() {
        #[derive(Deserialize)]
        struct Test {
            #[serde(deserialize_with = "deserialize_decimal")]
            value: Decimal,
        }

        let json = r#"{"value": "3500"}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert_eq!(test.value, Decimal::from_str("3500").unwrap());

        let json = r#"{"value": "0.02"}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert_eq!(test.value, Decimal::from_str("0.02").unwrap());
    }

    #[test]
    fn test_deserialize_decimal_from_number() {
        #[derive(Deserialize)]
        struct Test {
            #[serde(deserialize_with = "deserialize_decimal")]
            value: Decimal,
        }

        let json = r#"{"value": 3500}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert_eq!(test.value, Decimal::from(3500));

        let json = r#"{"value": 3500.5}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert!(test.value > Decimal::from(3500) && test.value < Decimal::from(3501));
    }

    #[test]
    fn test_deserialize_bool_flexible() {
        #[derive(Deserialize)]
        struct Test {
            #[serde(deserialize_with = "deserialize_bool_flexible")]
            flag: bool,
        }

        let json = r#"{"flag": true}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert!(test.flag);

        let json = r#"{"flag": "true"}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert!(test.flag);

        let json = r#"{"flag": "false"}"#;
        let test: Test = serde_json::from_str(json).unwrap();
        assert!(!test.flag);
    }

    #[test]
    fn test_serialize_decimal() {
        use serde::Serialize;

        #[derive(Serialize)]
        struct Test {
            #[serde(serialize_with = "serialize_decimal")]
            value: Decimal,
        }

        let test = Test {
            value: Decimal::from_str("3500.25").unwrap(),
        };
        let json = serde_json::to_string(&test).unwrap();
        assert_eq!(json, r#"{"value":"3500.25"}"#);
    }
}
