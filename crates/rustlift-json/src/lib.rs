//! High-performance JSON engine for RustLift.
//!
//! Provides parsing, serialization, structural validation, buffer-reusing
//! serialization, and batch operations independent of any host language.

use rustlift_core::{Result, RustLiftError};
use serde_json::Value;

/// Parses a JSON string slice into a [`serde_json::Value`].
pub fn loads_str(input: &str) -> Result<Value> {
    if input.trim().is_empty() {
        return Err(RustLiftError::InvalidInput("empty JSON input".to_string()));
    }
    serde_json::from_str(input).map_err(|e| RustLiftError::InvalidInput(e.to_string()))
}

/// Parses a JSON byte slice (UTF-8) into a [`serde_json::Value`].
pub fn loads_bytes(input: &[u8]) -> Result<Value> {
    let s = std::str::from_utf8(input)
        .map_err(|e| RustLiftError::InvalidInput(format!("invalid UTF-8: {e}")))?;
    loads_str(s)
}

/// Serializes a [`serde_json::Value`] into a newly allocated JSON [`String`].
pub fn dumps_value(value: &Value) -> Result<String> {
    serde_json::to_string(value).map_err(|e| RustLiftError::SerializationError(e.to_string()))
}

/// Serializes a [`serde_json::Value`] into a caller-provided reusable buffer.
///
/// Clears the buffer before writing while retaining its allocated capacity.
pub fn dumps_value_into(value: &Value, buf: &mut Vec<u8>) -> Result<()> {
    buf.clear();
    serde_json::to_writer(buf, value).map_err(|e| RustLiftError::SerializationError(e.to_string()))
}

/// Validates whether a string slice contains structurally valid JSON.
pub fn validate_json(input: &str) -> Result<()> {
    if input.trim().is_empty() {
        return Err(RustLiftError::InvalidInput("empty JSON input".to_string()));
    }
    let _: serde::de::IgnoredAny =
        serde_json::from_str(input).map_err(|e| RustLiftError::InvalidInput(e.to_string()))?;
    Ok(())
}

/// Parses a batch of JSON strings into [`serde_json::Value`] items.
pub fn loads_batch(inputs: &[&str]) -> Result<Vec<Value>> {
    let mut out = Vec::with_capacity(inputs.len());
    for &item in inputs {
        out.push(loads_str(item)?);
    }
    Ok(out)
}

/// Serializes a batch of [`serde_json::Value`] items into JSON strings,
/// reusing a single intermediate byte buffer to minimize allocations.
pub fn dumps_batch(values: &[Value]) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(values.len());
    let mut buf = Vec::with_capacity(1024);
    for val in values {
        dumps_value_into(val, &mut buf)?;
        let s = std::str::from_utf8(&buf)
            .map_err(|e| RustLiftError::SerializationError(e.to_string()))?
            .to_owned();
        out.push(s);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn loads_and_dumps_roundtrip() {
        let raw = r#"{"name":"RustLift","version":1,"active":true,"tags":["fast","safe"]}"#;
        let val = loads_str(raw).expect("valid JSON");
        assert_eq!(val["name"], "RustLift");
        assert_eq!(val["active"], true);

        let dumped = dumps_value(&val).expect("serializes");
        let reparsed = loads_str(&dumped).expect("reparses");
        assert_eq!(val, reparsed);
    }

    #[test]
    fn empty_and_invalid_json_return_errors() {
        assert!(loads_str("").is_err());
        assert!(loads_str("   ").is_err());
        assert!(loads_str("{invalid}").is_err());
        assert!(validate_json("").is_err());
        assert!(validate_json("[1, 2,").is_err());
    }

    #[test]
    fn unicode_and_special_characters() {
        let raw = r#"{"greeting":"Hola 🚀 世界","escaped":"line1\nline2\t\"ok\""}"#;
        let val = loads_str(raw).expect("unicode JSON");
        assert_eq!(val["greeting"], "Hola 🚀 世界");
        let dumped = dumps_value(&val).expect("dumps unicode");
        assert_eq!(loads_str(&dumped).unwrap(), val);
    }

    #[test]
    fn buffer_reuse_preserves_capacity_and_correctness() {
        let mut buf = Vec::with_capacity(128);
        let v1 = json!({"a": 1});
        let v2 = json!({"b": "longer string value"});

        dumps_value_into(&v1, &mut buf).unwrap();
        assert_eq!(std::str::from_utf8(&buf).unwrap(), r#"{"a":1}"#);

        dumps_value_into(&v2, &mut buf).unwrap();
        assert_eq!(
            std::str::from_utf8(&buf).unwrap(),
            r#"{"b":"longer string value"}"#
        );
        assert!(buf.capacity() >= 128);
    }

    #[test]
    fn batch_operations_work() {
        let inputs = vec![r#"{"id":1}"#, r#"{"id":2}"#, r#"{"id":3}"#];
        let parsed = loads_batch(&inputs).unwrap();
        assert_eq!(parsed.len(), 3);
        let serialized = dumps_batch(&parsed).unwrap();
        assert_eq!(
            serialized,
            vec![r#"{"id":1}"#, r#"{"id":2}"#, r#"{"id":3}"#]
        );
    }
}
