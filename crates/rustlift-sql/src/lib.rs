//! Direct SQLite-to-JSON byte serialization without intermediate Python dicts.

use rusqlite::{types::ValueRef, Connection, OpenFlags};
use rustlift_core::{Result, RustLiftError};
use serde::ser::{SerializeMap, SerializeSeq, Serializer};
use std::io::Write;

/// Executes a read-only SQLite query and writes the resulting rows as a JSON
/// array directly into a `Vec<u8>`.
pub fn query_json_bytes(db_path: &str, sql: &str) -> Result<Vec<u8>> {
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| RustLiftError::InvalidInput(format!("sqlite open error: {e}")))?;

    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| RustLiftError::InvalidInput(format!("sqlite prepare error: {e}")))?;

    let col_names: Vec<String> = stmt
        .column_names()
        .into_iter()
        .map(str::to_owned)
        .collect();

    let mut buf = Vec::with_capacity(4096);
    {
        let mut ser = serde_json::Serializer::new(&mut buf);
        let mut seq = ser
            .serialize_seq(None)
            .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;

        let mut rows = stmt
            .query([])
            .map_err(|e| RustLiftError::InvalidInput(format!("sqlite query error: {e}")))?;

        while let Some(row) = rows
            .next()
            .map_err(|e| RustLiftError::InvalidInput(format!("sqlite row error: {e}")))?
        {
            seq.serialize_element(&RowSerialize {
                row,
                col_names: &col_names,
            })
            .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
        }
        SerializeSeq::end(seq)
            .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
    }
    buf.flush()
        .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
    Ok(buf)
}

/// Executes a PostgreSQL query and writes rows directly as a JSON array into `Vec<u8>`.
pub fn postgres_query_json_bytes(dsn: &str, sql: &str) -> Result<Vec<u8>> {
    use postgres::{Client, NoTls, types::Type};

    let mut client = Client::connect(dsn, NoTls)
        .map_err(|e| RustLiftError::InvalidInput(format!("postgres connect error: {e}")))?;

    let rows = client
        .query(sql, &[])
        .map_err(|e| RustLiftError::InvalidInput(format!("postgres query error: {e}")))?;

    let mut buf = Vec::with_capacity(4096);
    {
        let mut ser = serde_json::Serializer::new(&mut buf);
        let mut seq = ser
            .serialize_seq(Some(rows.len()))
            .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;

        for row in &rows {
            let cols = row.columns();
            let mut map_entries: Vec<(&str, serde_json::Value)> = Vec::with_capacity(cols.len());
            for (i, col) in cols.iter().enumerate() {
                let val = match *col.type_() {
                    Type::BOOL => row
                        .try_get::<_, Option<bool>>(i)
                        .ok()
                        .flatten()
                        .map(serde_json::Value::Bool)
                        .unwrap_or(serde_json::Value::Null),
                    Type::INT2 => row
                        .try_get::<_, Option<i16>>(i)
                        .ok()
                        .flatten()
                        .map(|v| serde_json::Value::Number(v.into()))
                        .unwrap_or(serde_json::Value::Null),
                    Type::INT4 => row
                        .try_get::<_, Option<i32>>(i)
                        .ok()
                        .flatten()
                        .map(|v| serde_json::Value::Number(v.into()))
                        .unwrap_or(serde_json::Value::Null),
                    Type::INT8 => row
                        .try_get::<_, Option<i64>>(i)
                        .ok()
                        .flatten()
                        .map(|v| serde_json::Value::Number(v.into()))
                        .unwrap_or(serde_json::Value::Null),
                    Type::FLOAT4 => row
                        .try_get::<_, Option<f32>>(i)
                        .ok()
                        .flatten()
                        .and_then(|v| serde_json::Number::from_f64(f64::from(v)))
                        .map(serde_json::Value::Number)
                        .unwrap_or(serde_json::Value::Null),
                    Type::FLOAT8 => row
                        .try_get::<_, Option<f64>>(i)
                        .ok()
                        .flatten()
                        .and_then(serde_json::Number::from_f64)
                        .map(serde_json::Value::Number)
                        .unwrap_or(serde_json::Value::Null),
                    _ => row
                        .try_get::<_, Option<String>>(i)
                        .ok()
                        .flatten()
                        .map(serde_json::Value::String)
                        .unwrap_or(serde_json::Value::Null),
                };
                map_entries.push((col.name(), val));
            }
            SerializeSeq::serialize_element(&mut seq, &PgRowSerialize(&map_entries))
                .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
        }
        SerializeSeq::end(seq).map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
    }
    buf.flush()
        .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
    Ok(buf)
}

struct PgRowSerialize<'a>(&'a [(&'a str, serde_json::Value)]);

impl<'a> serde::Serialize for PgRowSerialize<'a> {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (k, v) in self.0 {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

/// Executes a MySQL query and writes rows directly as a JSON array into `Vec<u8>`.
pub fn mysql_query_json_bytes(url: &str, sql: &str) -> Result<Vec<u8>> {
    use mysql::{prelude::Queryable, Pool, Value as MyVal};

    let pool = Pool::new(url)
        .map_err(|e| RustLiftError::InvalidInput(format!("mysql url error: {e}")))?;
    let mut conn = pool
        .get_conn()
        .map_err(|e| RustLiftError::InvalidInput(format!("mysql connect error: {e}")))?;

    let result = conn
        .query_iter(sql)
        .map_err(|e| RustLiftError::InvalidInput(format!("mysql query error: {e}")))?;

    let col_names: Vec<String> = result
        .columns()
        .as_ref()
        .iter()
        .map(|c| c.name_str().into_owned())
        .collect();

    let mut buf = Vec::with_capacity(4096);
    {
        let mut ser = serde_json::Serializer::new(&mut buf);
        let mut seq = ser
            .serialize_seq(None)
            .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;

        for row_res in result {
            let row = row_res
                .map_err(|e| RustLiftError::InvalidInput(format!("mysql row error: {e}")))?;
            let mut entries: Vec<(&str, serde_json::Value)> = Vec::with_capacity(col_names.len());
            for (idx, name) in col_names.iter().enumerate() {
                let val = match row.as_ref(idx) {
                    Some(MyVal::NULL) | None => serde_json::Value::Null,
                    Some(MyVal::Int(i)) => serde_json::Value::Number((*i).into()),
                    Some(MyVal::UInt(u)) => serde_json::Value::Number((*u).into()),
                    Some(MyVal::Float(f)) => serde_json::Number::from_f64(f64::from(*f))
                        .map(serde_json::Value::Number)
                        .unwrap_or(serde_json::Value::Null),
                    Some(MyVal::Double(d)) => serde_json::Number::from_f64(*d)
                        .map(serde_json::Value::Number)
                        .unwrap_or(serde_json::Value::Null),
                    Some(MyVal::Bytes(b)) => {
                        let s = String::from_utf8_lossy(b).into_owned();
                        serde_json::Value::String(s)
                    }
                    Some(other) => serde_json::Value::String(format!("{other:?}")),
                };
                entries.push((name.as_str(), val));
            }
            SerializeSeq::serialize_element(&mut seq, &PgRowSerialize(&entries))
                .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
        }
        SerializeSeq::end(seq).map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
    }
    buf.flush()
        .map_err(|e| RustLiftError::SerializationError(e.to_string()))?;
    Ok(buf)
}

struct RowSerialize<'a> {
    row: &'a rusqlite::Row<'a>,
    col_names: &'a [String],
}

impl<'a> serde::Serialize for RowSerialize<'a> {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.col_names.len()))?;
        for (idx, name) in self.col_names.iter().enumerate() {
            let val = self
                .row
                .get_ref(idx)
                .map_err(|e| serde::ser::Error::custom(e.to_string()))?;
            map.serialize_entry(name, &SqliteValSerialize(val))?;
        }
        map.end()
    }
}

struct SqliteValSerialize<'a>(ValueRef<'a>);

impl<'a> serde::Serialize for SqliteValSerialize<'a> {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.0 {
            ValueRef::Null => serializer.serialize_unit(),
            ValueRef::Integer(i) => serializer.serialize_i64(i),
            ValueRef::Real(f) => {
                if f.is_finite() {
                    serializer.serialize_f64(f)
                } else {
                    serializer.serialize_unit()
                }
            }
            ValueRef::Text(t) => {
                let s = std::str::from_utf8(t)
                    .map_err(|e| serde::ser::Error::custom(e.to_string()))?;
                serializer.serialize_str(s)
            }
            ValueRef::Blob(b) => serializer.serialize_bytes(b),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_json_bytes_reads_sqlite_file() {
        let dir = std::env::temp_dir();
        let db_path = dir.join("rustlift_sql_unit_test.db");
        let _ = std::fs::remove_file(&db_path);

        let conn = Connection::open(&db_path).unwrap();
        conn.execute(
            "CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT, price REAL)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO items (id, name, price) VALUES (1, 'alpha', 9.5)",
            [],
        )
        .unwrap();
        drop(conn);

        let bytes = query_json_bytes(
            db_path.to_str().unwrap(),
            "SELECT id, name, price FROM items",
        )
        .unwrap();
        let json_str = std::str::from_utf8(&bytes).unwrap();
        assert_eq!(json_str, r#"[{"id":1,"name":"alpha","price":9.5}]"#);

        let _ = std::fs::remove_file(&db_path);
    }
}
