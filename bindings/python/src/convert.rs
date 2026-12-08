use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString};
use serde_json::{Map, Number, Value};

pub fn py_to_value(obj: &Bound<'_, PyAny>) -> PyResult<Value> {
    if obj.is_none() {
        return Ok(Value::Null);
    }
    if let Ok(b) = obj.downcast::<PyBool>() {
        return Ok(Value::Bool(b.is_true()));
    }
    if let Ok(i) = obj.downcast::<PyInt>() {
        let v: i64 = i.extract()?;
        return Ok(Value::Number(Number::from(v)));
    }
    if let Ok(f) = obj.downcast::<PyFloat>() {
        let v = f.value();
        let num = Number::from_f64(v).ok_or_else(|| {
            PyValueError::new_err("out of range float values (NaN/Infinity) are not valid JSON")
        })?;
        return Ok(Value::Number(num));
    }
    if let Ok(s) = obj.downcast::<PyString>() {
        return Ok(Value::String(s.to_str()?.to_owned()));
    }
    if let Ok(list) = obj.downcast::<PyList>() {
        let mut arr = Vec::with_capacity(list.len());
        for item in list.iter() {
            arr.push(py_to_value(&item)?);
        }
        return Ok(Value::Array(arr));
    }
    if let Ok(dict) = obj.downcast::<PyDict>() {
        let mut map = Map::with_capacity(dict.len());
        for (k, v) in dict.iter() {
            let key_str = k
                .downcast::<PyString>()
                .map_err(|_| PyTypeError::new_err("object keys must be strings"))?
                .to_str()?
                .to_owned();
            map.insert(key_str, py_to_value(&v)?);
        }
        return Ok(Value::Object(map));
    }
    Err(PyTypeError::new_err(format!(
        "unsupported type '{}'",
        obj.get_type().name()?
    )))
}

pub fn value_to_py<'py>(py: Python<'py>, val: &Value) -> PyResult<Bound<'py, PyAny>> {
    match val {
        Value::Null => Ok(py.None().into_bound(py)),
        Value::Bool(b) => Ok(PyBool::new(py, *b).to_owned().into_any()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                match i.into_pyobject(py) {
                    Ok(o) => Ok(o.into_any()),
                    Err(e) => match e {},
                }
            } else if let Some(u) = n.as_u64() {
                match u.into_pyobject(py) {
                    Ok(o) => Ok(o.into_any()),
                    Err(e) => match e {},
                }
            } else if let Some(f) = n.as_f64() {
                match f.into_pyobject(py) {
                    Ok(o) => Ok(o.into_any()),
                    Err(e) => match e {},
                }
            } else {
                Err(PyValueError::new_err("unsupported number"))
            }
        }
        Value::String(s) => Ok(PyString::new(py, s).into_any()),
        Value::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(value_to_py(py, item)?)?;
            }
            Ok(list.into_any())
        }
        Value::Object(map) => {
            let dict = PyDict::new(py);
            for (k, v) in map {
                dict.set_item(k, value_to_py(py, v)?)?;
            }
            Ok(dict.into_any())
        }
    }
}
