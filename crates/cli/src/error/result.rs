/// Result type for fallible operations in this crate.
pub(crate) type Result<T> = std::result::Result<T, crate::error::Error>;
