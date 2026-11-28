//! `AdmitError`: why `admit_existing` could not admit the store at a path.

/// Why the store at a path was not admitted.
#[derive(Debug)]
pub enum AdmitError {
    /// The path is not valid UTF-8; the Kit takes paths as text.
    NotUtf8,
    /// The Kit's admission refused.
    Kit(persistence_kit::StorageError),
}
