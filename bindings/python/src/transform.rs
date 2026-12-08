use crate::convert::{py_to_value, value_to_py};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

fn convert_list(records: &Bound<'_, PyList>) -> PyResult<Vec<serde_json::Value>> {
    let mut vals = Vec::with_capacity(records.len());
    for item in records.iter() {
        vals.push(py_to_value(&item)?);
    }
    Ok(vals)
}

fn to_py_list<'py>(py: Python<'py>, vals: &[serde_json::Value]) -> PyResult<Bound<'py, PyList>> {
    let out = PyList::empty(py);
    for v in vals {
        out.append(value_to_py(py, v)?)?;
    }
    Ok(out)
}

#[pyfunction]
fn filter_eq<'py>(
    py: Python<'py>,
    records: &Bound<'py, PyList>,
    field: &str,
    value: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyList>> {
    let vals = convert_list(records)?;
    let expected = py_to_value(value)?;
    let res = py.allow_threads(|| rustlift_transform::filter_eq(&vals, field, &expected));
    to_py_list(py, &res)
}

#[pyfunction]
fn project<'py>(
    py: Python<'py>,
    records: &Bound<'py, PyList>,
    fields: Vec<String>,
) -> PyResult<Bound<'py, PyList>> {
    let vals = convert_list(records)?;
    let res = py.allow_threads(|| {
        let refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        rustlift_transform::project_fields(&vals, &refs)
    });
    to_py_list(py, &res)
}

#[pyfunction]
#[pyo3(signature = (records, field, descending=false))]
fn sort_by<'py>(
    py: Python<'py>,
    records: &Bound<'py, PyList>,
    field: &str,
    descending: bool,
) -> PyResult<Bound<'py, PyList>> {
    let vals = convert_list(records)?;
    let res = py.allow_threads(|| rustlift_transform::sort_by_field(&vals, field, descending));
    to_py_list(py, &res)
}

#[pyfunction]
fn dedup_by<'py>(
    py: Python<'py>,
    records: &Bound<'py, PyList>,
    field: &str,
) -> PyResult<Bound<'py, PyList>> {
    let vals = convert_list(records)?;
    let res = py.allow_threads(|| rustlift_transform::dedup_by_field(&vals, field));
    to_py_list(py, &res)
}

#[pyfunction]
fn aggregate<'py>(
    py: Python<'py>,
    records: &Bound<'py, PyList>,
    field: &str,
) -> PyResult<Bound<'py, PyDict>> {
    let vals = convert_list(records)?;
    let agg = py.allow_threads(|| rustlift_transform::aggregate_numeric(&vals, field));
    let dict = PyDict::new(py);
    dict.set_item("count", agg.count)?;
    dict.set_item("sum", agg.sum)?;
    dict.set_item("avg", agg.avg)?;
    dict.set_item("min", agg.min)?;
    dict.set_item("max", agg.max)?;
    Ok(dict)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(filter_eq, m)?)?;
    m.add_function(wrap_pyfunction!(project, m)?)?;
    m.add_function(wrap_pyfunction!(sort_by, m)?)?;
    m.add_function(wrap_pyfunction!(dedup_by, m)?)?;
    m.add_function(wrap_pyfunction!(aggregate, m)?)?;
    Ok(())
}
