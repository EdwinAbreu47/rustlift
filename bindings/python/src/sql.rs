use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyBool, PyBytes, PyList, PyTuple};
use rustlift_sql::SqlParam;

fn py_to_sql_param(obj: &Bound<'_, PyAny>) -> PyResult<SqlParam> {
    if obj.is_none() {
        return Ok(SqlParam::Null);
    }
    if obj.is_instance_of::<PyBool>() {
        return Ok(SqlParam::Bool(obj.extract::<bool>()?));
    }
    if let Ok(i) = obj.extract::<i64>() {
        return Ok(SqlParam::Int(i));
    }
    if let Ok(f) = obj.extract::<f64>() {
        return Ok(SqlParam::Float(f));
    }
    if let Ok(s) = obj.extract::<String>() {
        return Ok(SqlParam::Text(s));
    }
    // Fallback for datetime/date/UUID/Decimal: use str(obj)
    let s = obj.str()?.extract::<String>()?;
    Ok(SqlParam::Text(s))
}

fn extract_params(params: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<SqlParam>> {
    let Some(seq) = params else {
        return Ok(Vec::new());
    };
    if seq.is_none() {
        return Ok(Vec::new());
    }
    if let Ok(list) = seq.downcast::<PyList>() {
        let mut out = Vec::with_capacity(list.len());
        for item in list.iter() {
            out.push(py_to_sql_param(&item)?);
        }
        return Ok(out);
    }
    if let Ok(tup) = seq.downcast::<PyTuple>() {
        let mut out = Vec::with_capacity(tup.len());
        for item in tup.iter() {
            out.push(py_to_sql_param(&item)?);
        }
        return Ok(out);
    }
    let mut out = Vec::new();
    for item in seq.try_iter()? {
        out.push(py_to_sql_param(&item?)?);
    }
    Ok(out)
}

#[pyfunction]
#[pyo3(signature = (db_path, sql, params=None))]
fn query_json_bytes<'py>(
    py: Python<'py>,
    db_path: &str,
    sql: &str,
    params: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let sql_params = extract_params(params)?;
    let bytes = py
        .allow_threads(|| rustlift_sql::query_json_bytes_params(db_path, sql, &sql_params))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (dsn, sql, params=None))]
fn postgres_query_json_bytes<'py>(
    py: Python<'py>,
    dsn: &str,
    sql: &str,
    params: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let sql_params = extract_params(params)?;
    let bytes = py
        .allow_threads(|| rustlift_sql::postgres_query_json_bytes_params(dsn, sql, &sql_params))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (url, sql, params=None))]
fn mysql_query_json_bytes<'py>(
    py: Python<'py>,
    url: &str,
    sql: &str,
    params: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let sql_params = extract_params(params)?;
    let bytes = py
        .allow_threads(|| rustlift_sql::mysql_query_json_bytes_params(url, sql, &sql_params))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(query_json_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(postgres_query_json_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(mysql_query_json_bytes, m)?)?;
    Ok(())
}
