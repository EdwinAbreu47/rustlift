use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde_json::Value;

fn parse_either(data: Either<String, Buffer>) -> Result<Value> {
    match data {
        Either::A(s) => rustlift_json::loads_str(&s),
        Either::B(buf) => rustlift_json::loads_bytes(buf.as_ref()),
    }
    .map_err(|e| Error::from_reason(e.to_string()))
}

#[napi(namespace = "json")]
pub fn loads(data: Either<String, Buffer>) -> Result<Value> {
    parse_either(data)
}

#[napi(namespace = "json")]
pub fn dumps(obj: Value) -> Result<String> {
    rustlift_json::dumps_value(&obj).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi(namespace = "json")]
pub fn dumps_bytes(obj: Value) -> Result<Buffer> {
    let mut buf = Vec::with_capacity(256);
    rustlift_json::dumps_value_into(&obj, &mut buf)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(buf))
}

#[napi(namespace = "json")]
pub fn validate(data: Either<String, Buffer>) -> bool {
    match data {
        Either::A(s) => rustlift_json::validate_json(&s).is_ok(),
        Either::B(buf) => std::str::from_utf8(buf.as_ref())
            .map(|s| rustlift_json::validate_json(s).is_ok())
            .unwrap_or(false),
    }
}

#[napi(namespace = "json")]
pub fn loads_batch(items: Vec<Either<String, Buffer>>) -> Result<Vec<Value>> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(parse_either(item)?);
    }
    Ok(out)
}

#[napi(namespace = "json")]
pub fn dumps_batch(items: Vec<Value>) -> Result<Vec<String>> {
    rustlift_json::dumps_batch(&items).map_err(|e| Error::from_reason(e.to_string()))
}
