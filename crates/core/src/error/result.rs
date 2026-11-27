/// Result type for fallible operations in this crate.
pub type Result<T> = std::result::Result<T, crate::error::Error>;
