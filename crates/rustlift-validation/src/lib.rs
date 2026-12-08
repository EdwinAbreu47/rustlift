//! Compiled schema and batch validation engine for RustLift.

use regex::Regex;
use rustlift_core::{Result, RustLiftError};
use rustlift_parallel::map_with_threshold;
use serde_json::Value;
use std::collections::HashMap;

/// Supported primitive and container field types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    String,
    Int,
    Float,
    Bool,
    Object,
    Array,
}

/// Validation rule for a single field.
#[derive(Debug, Clone)]
pub struct FieldRule {
    pub field_type: FieldType,
    pub required: bool,
    pub nullable: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub min_len: Option<usize>,
    pub max_len: Option<usize>,
    pub pattern: Option<Regex>,
}

impl FieldRule {
    pub fn new(field_type: FieldType) -> Self {
        Self {
            field_type,
            required: true,
            nullable: false,
            min: None,
            max: None,
            min_len: None,
            max_len: None,
            pattern: None,
        }
    }

    pub fn with_pattern(mut self, pat: &str) -> Result<Self> {
        let re = Regex::new(pat)
            .map_err(|e| RustLiftError::InvalidInput(format!("invalid regex '{pat}': {e}")))?;
        self.pattern = Some(re);
        Ok(self)
    }
}

/// Compiled validation schema reusable across records and batches.
#[derive(Debug, Clone)]
pub struct Schema {
    fields: HashMap<String, FieldRule>,
}

impl Schema {
    pub fn new(fields: HashMap<String, FieldRule>) -> Self {
        Self { fields }
    }

    /// Validates a single JSON object record, returning a list of error messages.
    /// An empty `Vec` means the record is valid.
    pub fn validate_record(&self, record: &Value) -> Vec<String> {
        let Some(obj) = record.as_object() else {
            return vec!["record must be a JSON object".to_string()];
        };

        let mut errors = Vec::new();
        for (name, rule) in &self.fields {
            match obj.get(name) {
                None => {
                    if rule.required {
                        errors.push(format!("missing required field '{name}'"));
                    }
                }
                Some(Value::Null) => {
                    if !rule.nullable {
                        errors.push(format!("field '{name}' cannot be null"));
                    }
                }
                Some(val) => validate_value(name, val, rule, &mut errors),
            }
        }
        errors
    }

    /// Validates a batch of records, using Rayon when `records.len() >= parallel_threshold`.
    pub fn validate_batch(&self, records: &[Value], parallel_threshold: usize) -> Vec<Vec<String>> {
        map_with_threshold(records, parallel_threshold, |rec| self.validate_record(rec))
    }
}

fn validate_value(name: &str, val: &Value, rule: &FieldRule, errors: &mut Vec<String>) {
    match rule.field_type {
        FieldType::String => {
            let Some(s) = val.as_str() else {
                errors.push(format!("field '{name}' must be a string"));
                return;
            };
            let len = s.chars().count();
            if let Some(min_len) = rule.min_len {
                if len < min_len {
                    errors.push(format!("field '{name}' length {len} < min_len {min_len}"));
                }
            }
            if let Some(max_len) = rule.max_len {
                if len > max_len {
                    errors.push(format!("field '{name}' length {len} > max_len {max_len}"));
                }
            }
            if let Some(re) = &rule.pattern {
                if !re.is_match(s) {
                    errors.push(format!("field '{name}' does not match required pattern"));
                }
            }
        }
        FieldType::Int => {
            let Some(n) = val.as_i64() else {
                errors.push(format!("field '{name}' must be an integer"));
                return;
            };
            let f = n as f64;
            check_range(name, f, rule, errors);
        }
        FieldType::Float => {
            let Some(f) = val.as_f64() else {
                errors.push(format!("field '{name}' must be a float"));
                return;
            };
            check_range(name, f, rule, errors);
        }
        FieldType::Bool => {
            if !val.is_boolean() {
                errors.push(format!("field '{name}' must be a boolean"));
            }
        }
        FieldType::Object => {
            if !val.is_object() {
                errors.push(format!("field '{name}' must be an object"));
            }
        }
        FieldType::Array => {
            let Some(arr) = val.as_array() else {
                errors.push(format!("field '{name}' must be an array"));
                return;
            };
            if let Some(min_len) = rule.min_len {
                if arr.len() < min_len {
                    errors.push(format!(
                        "field '{name}' length {} < min_len {min_len}",
                        arr.len()
                    ));
                }
            }
            if let Some(max_len) = rule.max_len {
                if arr.len() > max_len {
                    errors.push(format!(
                        "field '{name}' length {} > max_len {max_len}",
                        arr.len()
                    ));
                }
            }
        }
    }
}

fn check_range(name: &str, val: f64, rule: &FieldRule, errors: &mut Vec<String>) {
    if let Some(min) = rule.min {
        if val < min {
            errors.push(format!("field '{name}' value {val} < min {min}"));
        }
    }
    if let Some(max) = rule.max {
        if val > max {
            errors.push(format!("field '{name}' value {val} > max {max}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_valid_and_invalid_records() {
        let mut fields = HashMap::new();
        let mut name_rule = FieldRule::new(FieldType::String)
            .with_pattern(r"^[a-zA-Z0-9_]+$")
            .unwrap();
        name_rule.min_len = Some(3);
        fields.insert("name".to_string(), name_rule);

        let mut age_rule = FieldRule::new(FieldType::Int);
        age_rule.min = Some(0.0);
        age_rule.max = Some(150.0);
        fields.insert("age".to_string(), age_rule);

        let schema = Schema::new(fields);

        assert!(schema
            .validate_record(&json!({"name": "alice_1", "age": 30}))
            .is_empty());

        let errs = schema.validate_record(&json!({"name": "a!", "age": 200}));
        assert_eq!(errs.len(), 3);
    }
}
