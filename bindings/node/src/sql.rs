use napi::bindgen_prelude::*;
use napi_derive::napi;
use rustlift_sql::SqlParam;
use serde_json::Value;

fn json_to_sql_params(params: Option<Vec<Value>>) -> Vec<SqlParam> {
    let Some(items) = params else {
        return Vec::new();
    };
    items
        .into_iter()
        .map(|v| match v {
            Value::Null => SqlParam::Null,
            Value::Bool(b) => SqlParam::Bool(b),
            Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    SqlParam::Int(i)
                } else if let Some(f) = n.as_f64() {
                    SqlParam::Float(f)
                } else {
                    SqlParam::Text(n.to_string())
                }
            }
            Value::String(s) => SqlParam::Text(s),
            other => SqlParam::Text(other.to_string()),
        })
        .collect()
}

#[napi(namespace = "sql")]
pub fn query_json_bytes(
    db_path: String,
    sql: String,
    params: Option<Vec<Value>>,
) -> Result<Buffer> {
    let sql_params = json_to_sql_params(params);
    let bytes = rustlift_sql::query_json_bytes_params(&db_path, &sql, &sql_params)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(bytes))
}

#[napi(namespace = "sql")]
pub fn query_json(db_path: String, sql: String, params: Option<Vec<Value>>) -> Result<String> {
    let sql_params = json_to_sql_params(params);
    let bytes = rustlift_sql::query_json_bytes_params(&db_path, &sql, &sql_params)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi(namespace = "sql")]
pub fn postgres_query_json_bytes(
    dsn: String,
    sql: String,
    params: Option<Vec<Value>>,
) -> Result<Buffer> {
    let sql_params = json_to_sql_params(params);
    let bytes = rustlift_sql::postgres_query_json_bytes_params(&dsn, &sql, &sql_params)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(bytes))
}

#[napi(namespace = "sql")]
pub fn mysql_query_json_bytes(
    url: String,
    sql: String,
    params: Option<Vec<Value>>,
) -> Result<Buffer> {
    let sql_params = json_to_sql_params(params);
    let bytes = rustlift_sql::mysql_query_json_bytes_params(&url, &sql, &sql_params)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(bytes))
}
