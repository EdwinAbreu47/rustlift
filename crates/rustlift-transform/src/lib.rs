//! High-performance data transformation engine for RustLift.
//!
//! Provides filter, projection, deduplication, sorting, grouping, and numeric
//! aggregation over collections of JSON object records.

use serde_json::{Map, Value};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

/// Filters records where `record[field] == expected`.
pub fn filter_eq(records: &[Value], field: &str, expected: &Value) -> Vec<Value> {
    records
        .iter()
        .filter(|rec| rec.get(field) == Some(expected))
        .cloned()
        .collect()
}

/// Projects each object record to only the requested `fields`.
pub fn project_fields(records: &[Value], fields: &[&str]) -> Vec<Value> {
    records
        .iter()
        .map(|rec| {
            let Some(obj) = rec.as_object() else {
                return Value::Null;
            };
            let mut out = Map::with_capacity(fields.len());
            for &f in fields {
                if let Some(v) = obj.get(f) {
                    out.insert(f.to_string(), v.clone());
                }
            }
            Value::Object(out)
        })
        .collect()
}

/// Deduplicates records by the stringified key of `record[field]`, keeping first occurrence.
pub fn dedup_by_field(records: &[Value], field: &str) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(records.len());
    for rec in records {
        let key = rec
            .get(field)
            .map(value_key)
            .unwrap_or_else(|| "__missing__".to_string());
        if seen.insert(key) {
            out.push(rec.clone());
        }
    }
    out
}

/// Sorts records by `record[field]` (numbers, strings, or bools).
pub fn sort_by_field(records: &[Value], field: &str, descending: bool) -> Vec<Value> {
    let mut out = records.to_vec();
    out.sort_by(|a, b| {
        let ord = cmp_opt_values(a.get(field), b.get(field));
        if descending {
            ord.reverse()
        } else {
            ord
        }
    });
    out
}

/// Groups records by `record[field]`.
pub fn group_by_field(records: &[Value], field: &str) -> HashMap<String, Vec<Value>> {
    let mut groups: HashMap<String, Vec<Value>> = HashMap::new();
    for rec in records {
        let key = rec
            .get(field)
            .map(value_key)
            .unwrap_or_else(|| "null".to_string());
        groups.entry(key).or_default().push(rec.clone());
    }
    groups
}

/// Summary statistics for numeric values in `record[field]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumericAggregate {
    pub count: usize,
    pub sum: f64,
    pub avg: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// Computes count, sum, avg, min, and max for numeric `record[field]`.
pub fn aggregate_numeric(records: &[Value], field: &str) -> NumericAggregate {
    let mut count = 0usize;
    let mut sum = 0.0f64;
    let mut min: Option<f64> = None;
    let mut max: Option<f64> = None;

    for rec in records {
        if let Some(v) = rec.get(field).and_then(Value::as_f64) {
            count += 1;
            sum += v;
            min = Some(min.map_or(v, |m| m.min(v)));
            max = Some(max.map_or(v, |m| m.max(v)));
        }
    }

    let avg = if count > 0 { sum / count as f64 } else { 0.0 };
    NumericAggregate {
        count,
        sum,
        avg,
        min,
        max,
    }
}

fn value_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn cmp_opt_values(a: Option<&Value>, b: Option<&Value>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(va), Some(vb)) => match (va.as_f64(), vb.as_f64()) {
            (Some(fa), Some(fb)) => fa.partial_cmp(&fb).unwrap_or(Ordering::Equal),
            _ => value_key(va).cmp(&value_key(vb)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn filter_project_dedup_sort_group_and_agg_work() {
        let records = vec![
            json!({"id": 2, "role": "eng", "score": 80.0}),
            json!({"id": 1, "role": "eng", "score": 90.0}),
            json!({"id": 1, "role": "sales", "score": 70.0}),
        ];

        let eng = filter_eq(&records, "role", &json!("eng"));
        assert_eq!(eng.len(), 2);

        let proj = project_fields(&eng, &["id", "score"]);
        assert_eq!(proj[0], json!({"id": 2, "score": 80.0}));

        let deduped = dedup_by_field(&records, "id");
        assert_eq!(deduped.len(), 2);

        let sorted = sort_by_field(&records, "id", false);
        assert_eq!(sorted[0]["id"], 1);

        let grouped = group_by_field(&records, "role");
        assert_eq!(grouped["eng"].len(), 2);
        assert_eq!(grouped["sales"].len(), 1);

        let agg = aggregate_numeric(&records, "score");
        assert_eq!(agg.count, 3);
        assert_eq!(agg.sum, 240.0);
        assert_eq!(agg.avg, 80.0);
        assert_eq!(agg.min, Some(70.0));
        assert_eq!(agg.max, Some(90.0));
    }
}
