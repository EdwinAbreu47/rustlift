use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi(namespace = "sql")]
pub fn query_json_bytes(db_path: String, sql: String) -> Result<Buffer> {
    let bytes = rustlift_sql::query_json_bytes(&db_path, &sql)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(bytes))
}

#[napi(namespace = "sql")]
pub fn query_json(db_path: String, sql: String) -> Result<String> {
    let bytes = rustlift_sql::query_json_bytes(&db_path, &sql)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| Error::from_reason(e.to_string()))
}

#[napi(namespace = "sql")]
pub fn postgres_query_json_bytes(dsn: String, sql: String) -> Result<Buffer> {
    let bytes = rustlift_sql::postgres_query_json_bytes(&dsn, &sql)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(bytes))
}

#[napi(namespace = "sql")]
pub fn mysql_query_json_bytes(url: String, sql: String) -> Result<Buffer> {
    let bytes = rustlift_sql::mysql_query_json_bytes(&url, &sql)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(Buffer::from(bytes))
}
