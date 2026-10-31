//! The stand-in project handle.

use std::path::PathBuf;

/// A project handle that holds nothing but its root: what the server opens until the store lane's index handle
/// replaces it, so the table's open, idle close and release run end to end without a database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeProject {
    pub root: PathBuf,
}
