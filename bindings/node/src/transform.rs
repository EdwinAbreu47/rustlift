use napi_derive::napi;
use serde_json::Value;
use std::collections::HashMap;

#[napi(object, namespace = "transform")]
pub struct NumericAggregateResult {
    pub count: u32,
    pub sum: f64,
    pub avg: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[napi(namespace = "transform")]
pub fn filter_eq(records: Vec<Value>, field: String, expected: Value) -> Vec<Value> {
    rustlift_transform::filter_eq(&records, &field, &expected)
}

#[napi(namespace = "transform")]
pub fn project(records: Vec<Value>, fields: Vec<String>) -> Vec<Value> {
    let refs: Vec<&str> = fields.iter().map(String::as_str).collect();
    rustlift_transform::project_fields(&records, &refs)
}

#[napi(namespace = "transform")]
pub fn sort_by(records: Vec<Value>, field: String, descending: Option<bool>) -> Vec<Value> {
    rustlift_transform::sort_by_field(&records, &field, descending.unwrap_or(false))
}

#[napi(namespace = "transform")]
pub fn dedup_by(records: Vec<Value>, field: String) -> Vec<Value> {
    rustlift_transform::dedup_by_field(&records, &field)
}

#[napi(namespace = "transform")]
pub fn group_by(records: Vec<Value>, field: String) -> HashMap<String, Vec<Value>> {
    rustlift_transform::group_by_field(&records, &field)
}

#[napi(namespace = "transform")]
pub fn aggregate(records: Vec<Value>, field: String) -> NumericAggregateResult {
    let agg = rustlift_transform::aggregate_numeric(&records, &field);
    NumericAggregateResult {
        count: agg.count as u32,
        sum: agg.sum,
        avg: agg.avg,
        min: agg.min,
        max: agg.max,
    }
}
