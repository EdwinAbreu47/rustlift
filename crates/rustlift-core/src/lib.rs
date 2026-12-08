//! Core types, error definitions, and configuration for RustLift.

use thiserror::Error;

/// Unified error type returned across all RustLift core crates.
///
/// Designed to be converted cleanly into host-language exceptions (e.g. Python
/// `ValueError` / `TypeError`) without panicking across FFI boundaries.
#[derive(Debug, Error)]
pub enum RustLiftError {
    /// Input data could not be parsed or is structurally invalid.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// Serialization to the target format failed.
    #[error("serialization error: {0}")]
    SerializationError(String),

    /// Input exceeded configured safety or memory limits.
    #[error("limit exceeded: {0}")]
    LimitExceeded(String),

    /// Unsupported type or operation.
    #[error("unsupported operation: {0}")]
    Unsupported(String),
}

/// Result alias for RustLift core operations.
pub type Result<T> = std::result::Result<T, RustLiftError>;

/// Engine configuration for batching and future parallel thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineConfig {
    /// Minimum number of items before parallel execution is considered.
    pub parallel_threshold: usize,
    /// Initial buffer capacity (in bytes) for reusable serialization buffers.
    pub initial_buffer_capacity: usize,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            parallel_threshold: 1000,
            initial_buffer_capacity: 4096,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_sane() {
        let cfg = EngineConfig::default();
        assert_eq!(cfg.parallel_threshold, 1000);
        assert_eq!(cfg.initial_buffer_capacity, 4096);
    }

    #[test]
    fn error_display_formats_cleanly() {
        let err = RustLiftError::InvalidInput("unexpected EOF".to_string());
        assert_eq!(err.to_string(), "invalid input: unexpected EOF");
    }
}
