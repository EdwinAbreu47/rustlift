use napi_derive::napi;

pub mod json;
pub mod sql;
pub mod transform;
pub mod validation;

#[napi]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
