use pyo3::prelude::*;

mod convert;
mod json;
mod sql;
mod transform;
mod validation;

#[pymodule]
fn _rustlift(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    let json_mod = PyModule::new(py, "json")?;
    json::register(&json_mod)?;
    m.add_submodule(&json_mod)?;

    let val_mod = PyModule::new(py, "validation")?;
    validation::register(&val_mod)?;
    m.add_submodule(&val_mod)?;

    let trans_mod = PyModule::new(py, "transform")?;
    transform::register(&trans_mod)?;
    m.add_submodule(&trans_mod)?;

    let sql_mod = PyModule::new(py, "sql")?;
    sql::register(&sql_mod)?;
    m.add_submodule(&sql_mod)?;

    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
