//! Reading a project's default index identity.

use super::{read_index_identity_at_database, IndexIdentity};
use ::store::location::database_path_in;
use std::path::Path;

/// The identity of the project's default index database as the store resolves it (`database_path_in(root,
/// None)`), or none when its metadata cannot be read.
pub fn read_index_identity(project_root: &Path) -> Option<IndexIdentity> {
    read_index_identity_at_database(&database_path_in(project_root, None))
}
