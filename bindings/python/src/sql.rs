use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

#[pyfunction]
fn query_json_bytes<'py>(
    py: Python<'py>,
    db_path: &str,
    sql: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .allow_threads(|| rustlift_sql::query_json_bytes(db_path, sql))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn postgres_query_json_bytes<'py>(
    py: Python<'py>,
    dsn: &str,
    sql: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .allow_threads(|| rustlift_sql::postgres_query_json_bytes(dsn, sql))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn mysql_query_json_bytes<'py>(
    py: Python<'py>,
    url: &str,
    sql: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .allow_threads(|| rustlift_sql::mysql_query_json_bytes(url, sql))
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(query_json_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(postgres_query_json_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(mysql_query_json_bytes, m)?)?;
    Ok(())
}
