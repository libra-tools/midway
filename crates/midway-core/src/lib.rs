//! Core types, isolation paths, and error boundaries for Midway.

pub mod paths;

pub use paths::{MidwayPaths, PathsError};

/// Core error type for Midway foundation operations.
pub type CoreError = PathsError;

/// Standard result type returned by `midway-core`.
pub type CoreResult<T> = Result<T, CoreError>;
