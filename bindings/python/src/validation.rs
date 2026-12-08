use crate::convert::py_to_value;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use rustlift_validation::{FieldRule, FieldType, Schema};
use std::collections::HashMap;

fn parse_field_type(s: &str) -> PyResult<FieldType> {
    match s {
        "str" | "string" => Ok(FieldType::String),
        "int" | "integer" => Ok(FieldType::Int),
        "float" | "number" => Ok(FieldType::Float),
        "bool" | "boolean" => Ok(FieldType::Bool),
        "dict" | "object" => Ok(FieldType::Object),
        "list" | "array" => Ok(FieldType::Array),
        _ => Err(PyValueError::new_err(format!("unknown field type '{s}'"))),
    }
}

fn build_schema(schema_dict: &Bound<'_, PyDict>) -> PyResult<Schema> {
    let mut fields = HashMap::with_capacity(schema_dict.len());
    for (k, v) in schema_dict.iter() {
        let name = k.extract::<String>()?;
        let spec = v.downcast::<PyDict>()?;
        let type_str: String = spec
            .get_item("type")?
            .ok_or_else(|| PyValueError::new_err(format!("field '{name}' missing 'type'")))?
            .extract()?;
        let mut rule = FieldRule::new(parse_field_type(&type_str)?);
        if let Some(req) = spec.get_item("required")? {
            rule.required = req.extract()?;
        }
        if let Some(null) = spec.get_item("nullable")? {
            rule.nullable = null.extract()?;
        }
        if let Some(min) = spec.get_item("min")? {
            rule.min = Some(min.extract()?);
        }
        if let Some(max) = spec.get_item("max")? {
            rule.max = Some(max.extract()?);
        }
        if let Some(min_len) = spec.get_item("min_len")? {
            rule.min_len = Some(min_len.extract()?);
        }
        if let Some(max_len) = spec.get_item("max_len")? {
            rule.max_len = Some(max_len.extract()?);
        }
        if let Some(pat) = spec.get_item("pattern")? {
            let pat_str: String = pat.extract()?;
            rule = rule
                .with_pattern(&pat_str)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
        }
        fields.insert(name, rule);
    }
    Ok(Schema::new(fields))
}

#[pyfunction]
#[pyo3(signature = (records, schema, parallel_threshold=1000))]
fn validate_batch(
    py: Python<'_>,
    records: &Bound<'_, PyList>,
    schema: &Bound<'_, PyDict>,
    parallel_threshold: usize,
) -> PyResult<Vec<Vec<String>>> {
    let compiled = build_schema(schema)?;
    let mut vals = Vec::with_capacity(records.len());
    for item in records.iter() {
        vals.push(py_to_value(&item)?);
    }
    Ok(py.allow_threads(|| compiled.validate_batch(&vals, parallel_threshold)))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(validate_batch, m)?)?;
    Ok(())
}
