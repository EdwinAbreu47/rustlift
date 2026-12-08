//! Stable C ABI for RustLift.
//!
//! All functions catch invalid pointers and never panic across the FFI boundary.

use std::ffi::c_char;
use std::slice;

static VERSION_CSTR: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

/// Returns a null-terminated static C string with the RustLift version.
#[no_mangle]
pub extern "C" fn rustlift_version() -> *const c_char {
    VERSION_CSTR.as_ptr().cast::<c_char>()
}

/// Validates a UTF-8 JSON buffer of length `len`.
///
/// Returns:
/// - `1` if valid JSON
/// - `0` if invalid JSON
/// - `-1` if `ptr` is null or contains invalid UTF-8
///
/// # Safety
/// `ptr` must point to at least `len` readable bytes, or be null.
#[no_mangle]
pub unsafe extern "C" fn rustlift_json_validate(ptr: *const c_char, len: usize) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    // SAFETY: Caller guarantees `ptr` is valid for `len` bytes when non-null.
    let bytes = unsafe { slice::from_raw_parts(ptr.cast::<u8>(), len) };
    let Ok(s) = std::str::from_utf8(bytes) else {
        return -1;
    };
    if rustlift_json::validate_json(s).is_ok() {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_validate_handles_valid_invalid_and_null() {
        let valid = b"{\"ok\":true}";
        let invalid = b"{bad";
        unsafe {
            assert_eq!(
                rustlift_json_validate(valid.as_ptr().cast(), valid.len()),
                1
            );
            assert_eq!(
                rustlift_json_validate(invalid.as_ptr().cast(), invalid.len()),
                0
            );
            assert_eq!(rustlift_json_validate(std::ptr::null(), 0), -1);
            assert!(!rustlift_version().is_null());
        }
    }
}
