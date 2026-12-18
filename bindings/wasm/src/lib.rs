use rustlift_validation::{FieldRule, FieldType, Schema};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

fn to_js_err(err: impl std::fmt::Display) -> JsError {
    JsError::new(&err.to_string())
}

fn to_js_value<T: serde::Serialize>(val: &T) -> Result<JsValue, JsError> {
    let ser = serde_wasm_bindgen::Serializer::json_compatible();
    val.serialize(&ser).map_err(to_js_err)
}

fn from_js_value<T: for<'de> Deserialize<'de>>(val: JsValue) -> Result<T, JsError> {
    serde_wasm_bindgen::from_value(val).map_err(to_js_err)
}

fn extract_json_input(data: &JsValue) -> Result<Value, JsError> {
    if let Some(s) = data.as_string() {
        return rustlift_json::loads_str(&s).map_err(to_js_err);
    }
    if data.is_instance_of::<js_sys::Uint8Array>() {
        let arr = js_sys::Uint8Array::new(data);
        let bytes = arr.to_vec();
        return rustlift_json::loads_bytes(&bytes).map_err(to_js_err);
    }
    Err(JsError::new("expected string or Uint8Array"))
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub fn json_loads(data: JsValue) -> Result<JsValue, JsError> {
    let val = extract_json_input(&data)?;
    to_js_value(&val)
}

#[wasm_bindgen]
pub fn json_dumps(obj: JsValue) -> Result<String, JsError> {
    let val: Value = from_js_value(obj)?;
    rustlift_json::dumps_value(&val).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn json_validate(data: JsValue) -> bool {
    if let Some(s) = data.as_string() {
        return rustlift_json::validate_json(&s).is_ok();
    }
    if data.is_instance_of::<js_sys::Uint8Array>() {
        let arr = js_sys::Uint8Array::new(&data);
        let bytes = arr.to_vec();
        return std::str::from_utf8(&bytes)
            .map(|s| rustlift_json::validate_json(s).is_ok())
            .unwrap_or(false);
    }
    false
}

#[wasm_bindgen]
pub fn json_loads_batch(items: Vec<JsValue>) -> Result<JsValue, JsError> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(extract_json_input(&item)?);
    }
    to_js_value(&out)
}

#[wasm_bindgen]
pub fn json_dumps_batch(items: JsValue) -> Result<Vec<String>, JsError> {
    let vals: Vec<Value> = from_js_value(items)?;
    rustlift_json::dumps_batch(&vals).map_err(to_js_err)
}

#[derive(Deserialize)]
struct FieldRuleInput {
    #[serde(rename = "type")]
    field_type: String,
    required: Option<bool>,
    nullable: Option<bool>,
    min: Option<f64>,
    max: Option<f64>,
    min_len: Option<usize>,
    max_len: Option<usize>,
    pattern: Option<String>,
}

fn parse_field_type(s: &str) -> Result<FieldType, JsError> {
    match s {
        "str" | "string" => Ok(FieldType::String),
        "int" | "integer" => Ok(FieldType::Int),
        "float" | "number" => Ok(FieldType::Float),
        "bool" | "boolean" => Ok(FieldType::Bool),
        "dict" | "object" => Ok(FieldType::Object),
        "list" | "array" => Ok(FieldType::Array),
        _ => Err(JsError::new(&format!("unknown field type '{s}'"))),
    }
}

fn build_schema(schema: JsValue) -> Result<Schema, JsError> {
    let map: HashMap<String, FieldRuleInput> = from_js_value(schema)?;
    let mut fields = HashMap::with_capacity(map.len());
    for (name, spec) in map {
        let mut rule = FieldRule::new(parse_field_type(&spec.field_type)?);
        if let Some(req) = spec.required {
            rule.required = req;
        }
        if let Some(null) = spec.nullable {
            rule.nullable = null;
        }
        rule.min = spec.min;
        rule.max = spec.max;
        rule.min_len = spec.min_len;
        rule.max_len = spec.max_len;
        if let Some(pat) = spec.pattern {
            rule = rule.with_pattern(&pat).map_err(to_js_err)?;
        }
        fields.insert(name, rule);
    }
    Ok(Schema::new(fields))
}

#[wasm_bindgen]
pub fn validation_validate_record(record: JsValue, schema: JsValue) -> Result<JsValue, JsError> {
    let compiled = build_schema(schema)?;
    let val: Value = from_js_value(record)?;
    to_js_value(&compiled.validate_record(&val))
}

#[wasm_bindgen]
pub fn validation_validate_batch(
    records: JsValue,
    schema: JsValue,
    parallel_threshold: Option<usize>,
) -> Result<JsValue, JsError> {
    let compiled = build_schema(schema)?;
    let vals: Vec<Value> = from_js_value(records)?;
    let res = compiled.validate_batch(&vals, parallel_threshold.unwrap_or(1000));
    to_js_value(&res)
}

#[wasm_bindgen]
pub fn transform_filter_eq(
    records: JsValue,
    field: String,
    expected: JsValue,
) -> Result<JsValue, JsError> {
    let vals: Vec<Value> = from_js_value(records)?;
    let exp: Value = from_js_value(expected)?;
    to_js_value(&rustlift_transform::filter_eq(&vals, &field, &exp))
}

#[wasm_bindgen]
pub fn transform_project(records: JsValue, fields: Vec<String>) -> Result<JsValue, JsError> {
    let vals: Vec<Value> = from_js_value(records)?;
    let refs: Vec<&str> = fields.iter().map(String::as_str).collect();
    to_js_value(&rustlift_transform::project_fields(&vals, &refs))
}

#[wasm_bindgen]
pub fn transform_sort_by(
    records: JsValue,
    field: String,
    descending: Option<bool>,
) -> Result<JsValue, JsError> {
    let vals: Vec<Value> = from_js_value(records)?;
    to_js_value(&rustlift_transform::sort_by_field(
        &vals,
        &field,
        descending.unwrap_or(false),
    ))
}

#[wasm_bindgen]
pub fn transform_dedup_by(records: JsValue, field: String) -> Result<JsValue, JsError> {
    let vals: Vec<Value> = from_js_value(records)?;
    to_js_value(&rustlift_transform::dedup_by_field(&vals, &field))
}

#[wasm_bindgen]
pub fn transform_group_by(records: JsValue, field: String) -> Result<JsValue, JsError> {
    let vals: Vec<Value> = from_js_value(records)?;
    to_js_value(&rustlift_transform::group_by_field(&vals, &field))
}

#[derive(serde::Serialize)]
struct NumericAggregateOut {
    count: usize,
    sum: f64,
    avg: f64,
    min: Option<f64>,
    max: Option<f64>,
}

#[wasm_bindgen]
pub fn transform_aggregate(records: JsValue, field: String) -> Result<JsValue, JsError> {
    let vals: Vec<Value> = from_js_value(records)?;
    let agg = rustlift_transform::aggregate_numeric(&vals, &field);
    to_js_value(&NumericAggregateOut {
        count: agg.count,
        sum: agg.sum,
        avg: agg.avg,
        min: agg.min,
        max: agg.max,
    })
}
