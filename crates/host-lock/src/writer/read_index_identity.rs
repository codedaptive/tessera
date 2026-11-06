//! Reading a project's legacy index identity.

use super::{read_index_identity_at_database, IndexIdentity};
use std::path::Path;

/// The identity of `<project_root>/.codegraph/codegraph.db`, or none when its metadata cannot be read.
/// This root-based API retains the fork's identity location; selected-target callers supply their database.
pub fn read_index_identity(project_root: &Path) -> Option<IndexIdentity> {
    read_index_identity_at_database(&project_root.join(".codegraph/codegraph.db"))
}
