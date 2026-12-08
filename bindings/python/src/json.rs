use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString};
use rustlift_core::RustLiftError;
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use std::fmt;

fn to_py_err(err: RustLiftError) -> PyErr {
    match err {
        RustLiftError::InvalidInput(msg)
        | RustLiftError::SerializationError(msg)
        | RustLiftError::LimitExceeded(msg) => PyValueError::new_err(msg),
        RustLiftError::Unsupported(msg) => PyTypeError::new_err(msg),
    }
}

fn extract_json_str<'a>(obj: &'a Bound<'a, PyAny>) -> PyResult<String> {
    if let Ok(s) = obj.downcast::<PyString>() {
        return Ok(s.to_str()?.to_owned());
    }
    if let Ok(b) = obj.downcast::<PyBytes>() {
        let s = std::str::from_utf8(b.as_bytes())
            .map_err(|e| PyValueError::new_err(format!("invalid UTF-8 bytes: {e}")))?;
        return Ok(s.to_owned());
    }
    Err(PyTypeError::new_err("expected str or bytes for JSON input"))
}

/// Direct `DeserializeSeed` into Python objects, bypassing `serde_json::Value`.
#[derive(Copy, Clone)]
struct PyValueSeed<'py> {
    py: Python<'py>,
}

impl<'de, 'py> DeserializeSeed<'de> for PyValueSeed<'py> {
    type Value = Bound<'py, PyAny>;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(PyValueVisitor { py: self.py })
    }
}

struct PyValueVisitor<'py> {
    py: Python<'py>,
}

impl<'de, 'py> Visitor<'de> for PyValueVisitor<'py> {
    type Value = Bound<'py, PyAny>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> {
        Ok(PyBool::new(self.py, v).to_owned().into_any())
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        match v.into_pyobject(self.py) {
            Ok(obj) => Ok(obj.into_any()),
            Err(infallible) => match infallible {},
        }
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        match v.into_pyobject(self.py) {
            Ok(obj) => Ok(obj.into_any()),
            Err(infallible) => match infallible {},
        }
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        match v.into_pyobject(self.py) {
            Ok(obj) => Ok(obj.into_any()),
            Err(infallible) => match infallible {},
        }
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(PyString::new(self.py, v).into_any())
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(self.py.None().into_bound(self.py))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(self.py.None().into_bound(self.py))
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let list = PyList::empty(self.py);
        let seed = PyValueSeed { py: self.py };
        while let Some(elem) = seq.next_element_seed(seed)? {
            list.append(elem)
                .map_err(|e| de::Error::custom(e.to_string()))?;
        }
        Ok(list.into_any())
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let dict = PyDict::new(self.py);
        let seed = PyValueSeed { py: self.py };
        while let Some((key, val)) = map.next_entry_seed(seed, seed)? {
            dict.set_item(key, val)
                .map_err(|e| de::Error::custom(e.to_string()))?;
        }
        Ok(dict.into_any())
    }
}

/// Direct `Serialize` wrapper for `Bound<'_, PyAny>`, bypassing `serde_json::Value`.
struct PyAnySerialize<'a, 'py>(&'a Bound<'py, PyAny>);

impl<'a, 'py> Serialize for PyAnySerialize<'a, 'py> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let obj = self.0;
        if obj.is_none() {
            return serializer.serialize_unit();
        }
        if let Ok(b) = obj.downcast::<PyBool>() {
            return serializer.serialize_bool(b.is_true());
        }
        if let Ok(i) = obj.downcast::<PyInt>() {
            let v: i64 = i
                .extract()
                .map_err(|e| serde::ser::Error::custom(e.to_string()))?;
            return serializer.serialize_i64(v);
        }
        if let Ok(f) = obj.downcast::<PyFloat>() {
            let v = f.value();
            if !v.is_finite() {
                return Err(serde::ser::Error::custom(
                    "out of range float values (NaN/Infinity) are not valid JSON",
                ));
            }
            return serializer.serialize_f64(v);
        }
        if let Ok(s) = obj.downcast::<PyString>() {
            let st = s
                .to_str()
                .map_err(|e| serde::ser::Error::custom(e.to_string()))?;
            return serializer.serialize_str(st);
        }
        if let Ok(list) = obj.downcast::<PyList>() {
            let mut seq = serializer.serialize_seq(Some(list.len()))?;
            for item in list.iter() {
                seq.serialize_element(&PyAnySerialize(&item))?;
            }
            return seq.end();
        }
        if let Ok(dict) = obj.downcast::<PyDict>() {
            let mut map = serializer.serialize_map(Some(dict.len()))?;
            for (k, v) in dict.iter() {
                let key_str = k
                    .downcast::<PyString>()
                    .map_err(|_| serde::ser::Error::custom("JSON object keys must be strings"))?
                    .to_str()
                    .map_err(|e| serde::ser::Error::custom(e.to_string()))?;
                map.serialize_entry(key_str, &PyAnySerialize(&v))?;
            }
            return map.end();
        }
        let type_name = obj
            .get_type()
            .name()
            .map(|n| n.to_string())
            .unwrap_or_else(|_| "unknown".to_string());

        // Native Django/Python types: datetime, date, time, UUID, Decimal
        if matches!(type_name.as_str(), "datetime" | "date" | "time") {
            if let Ok(iso) = obj.call_method0("isoformat") {
                if let Ok(s) = iso.downcast::<PyString>() {
                    if let Ok(st) = s.to_str() {
                        return serializer.serialize_str(st);
                    }
                }
            }
        } else if type_name == "UUID" {
            if let Ok(s) = obj.str() {
                if let Ok(st) = s.to_str() {
                    return serializer.serialize_str(st);
                }
            }
        } else if type_name == "Decimal" {
            if let Ok(f) = obj.extract::<f64>() {
                if f.is_finite() {
                    return serializer.serialize_f64(f);
                }
            }
        }

        Err(serde::ser::Error::custom(format!(
            "TYPE_ERROR:object of type '{type_name}' is not JSON serializable"
        )))
    }
}

#[pyfunction]
fn loads<'py>(py: Python<'py>, data: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let raw = extract_json_str(data)?;
    if raw.trim().is_empty() {
        return Err(PyValueError::new_err("empty JSON input"));
    }
    let mut de = serde_json::Deserializer::from_str(&raw);
    let val = PyValueSeed { py }
        .deserialize(&mut de)
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    de.end().map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(val)
}

#[pyfunction]
fn dumps(obj: &Bound<'_, PyAny>) -> PyResult<String> {
    serde_json::to_string(&PyAnySerialize(obj)).map_err(|e| {
        let msg = e.to_string();
        if let Some(rest) = msg.strip_prefix("TYPE_ERROR:") {
            PyTypeError::new_err(rest.to_owned())
        } else if msg.contains("JSON object keys must be strings") {
            PyTypeError::new_err(msg)
        } else {
            PyValueError::new_err(msg)
        }
    })
}

#[pyfunction]
fn dumps_bytes<'py>(py: Python<'py>, obj: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    let mut buf = Vec::with_capacity(256);
    serde_json::to_writer(&mut buf, &PyAnySerialize(obj)).map_err(|e| {
        let msg = e.to_string();
        if let Some(rest) = msg.strip_prefix("TYPE_ERROR:") {
            PyTypeError::new_err(rest.to_owned())
        } else if msg.contains("JSON object keys must be strings") {
            PyTypeError::new_err(msg)
        } else {
            PyValueError::new_err(msg)
        }
    })?;
    Ok(PyBytes::new(py, &buf))
}

#[pyfunction]
fn validate(py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<bool> {
    let raw = extract_json_str(data)?;
    match py.allow_threads(|| rustlift_json::validate_json(&raw)) {
        Ok(()) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[pyfunction]
fn loads_batch<'py>(py: Python<'py>, items: &Bound<'py, PyList>) -> PyResult<Bound<'py, PyList>> {
    let out = PyList::empty(py);
    for item in items.iter() {
        out.append(loads(py, &item)?)?;
    }
    Ok(out)
}

#[pyfunction]
fn dumps_batch(items: &Bound<'_, PyList>) -> PyResult<Vec<String>> {
    let mut out = Vec::with_capacity(items.len());
    let mut buf = Vec::with_capacity(1024);
    for item in items.iter() {
        buf.clear();
        serde_json::to_writer(&mut buf, &PyAnySerialize(&item)).map_err(|e| {
            let msg = e.to_string();
            if let Some(rest) = msg.strip_prefix("TYPE_ERROR:") {
                PyTypeError::new_err(rest.to_owned())
            } else if msg.contains("JSON object keys must be strings") {
                PyTypeError::new_err(msg)
            } else {
                PyValueError::new_err(msg)
            }
        })?;
        let s = std::str::from_utf8(&buf)
            .map_err(|e| to_py_err(RustLiftError::SerializationError(e.to_string())))?
            .to_owned();
        out.push(s);
    }
    Ok(out)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(loads, m)?)?;
    m.add_function(wrap_pyfunction!(dumps, m)?)?;
    m.add_function(wrap_pyfunction!(dumps_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(validate, m)?)?;
    m.add_function(wrap_pyfunction!(loads_batch, m)?)?;
    m.add_function(wrap_pyfunction!(dumps_batch, m)?)?;
    Ok(())
}
