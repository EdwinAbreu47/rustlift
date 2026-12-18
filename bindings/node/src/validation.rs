use napi::bindgen_prelude::*;
use napi_derive::napi;
use rustlift_validation::{FieldRule, FieldType, Schema};
use serde_json::Value;
use std::collections::HashMap;

#[napi(object, namespace = "validation")]
pub struct FieldRuleSpec {
    pub r#type: String,
    pub required: Option<bool>,
    pub nullable: Option<bool>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub min_len: Option<u32>,
    pub max_len: Option<u32>,
    pub pattern: Option<String>,
}

fn parse_field_type(s: &str) -> Result<FieldType> {
    match s {
        "str" | "string" => Ok(FieldType::String),
        "int" | "integer" => Ok(FieldType::Int),
        "float" | "number" => Ok(FieldType::Float),
        "bool" | "boolean" => Ok(FieldType::Bool),
        "dict" | "object" => Ok(FieldType::Object),
        "list" | "array" => Ok(FieldType::Array),
        _ => Err(Error::from_reason(format!("unknown field type '{s}'"))),
    }
}

fn build_schema(schema: HashMap<String, FieldRuleSpec>) -> Result<Schema> {
    let mut fields = HashMap::with_capacity(schema.len());
    for (name, spec) in schema {
        let mut rule = FieldRule::new(parse_field_type(&spec.r#type)?);
        if let Some(req) = spec.required {
            rule.required = req;
        }
        if let Some(null) = spec.nullable {
            rule.nullable = null;
        }
        rule.min = spec.min;
        rule.max = spec.max;
        rule.min_len = spec.min_len.map(|v| v as usize);
        rule.max_len = spec.max_len.map(|v| v as usize);
        if let Some(pat) = spec.pattern {
            rule = rule
                .with_pattern(&pat)
                .map_err(|e| Error::from_reason(e.to_string()))?;
        }
        fields.insert(name, rule);
    }
    Ok(Schema::new(fields))
}

#[napi(namespace = "validation")]
pub fn validate_record(
    record: Value,
    schema: HashMap<String, FieldRuleSpec>,
) -> Result<Vec<String>> {
    let compiled = build_schema(schema)?;
    Ok(compiled.validate_record(&record))
}

#[napi(namespace = "validation")]
pub fn validate_batch(
    records: Vec<Value>,
    schema: HashMap<String, FieldRuleSpec>,
    parallel_threshold: Option<u32>,
) -> Result<Vec<Vec<String>>> {
    let compiled = build_schema(schema)?;
    let threshold = parallel_threshold.unwrap_or(1000) as usize;
    Ok(compiled.validate_batch(&records, threshold))
}
