//! Reading the physical identity of one selected database.

use super::IndexIdentity;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Stats the exact database and its parent, without choosing a location or probing its schema.
/// The database identity and link count come from the same stat; missing metadata yields no identity.
pub(crate) fn read_index_identity_at_database(db_path: &Path) -> Option<IndexIdentity> {
    let dir = std::fs::metadata(db_path.parent()?).ok()?;
    let db = std::fs::metadata(db_path).ok()?;
    Some(IndexIdentity {
        dir_id: format!("{}:{}", dir.dev(), dir.ino()),
        db_id: format!("{}:{}", db.dev(), db.ino()),
        db_links: db.nlink(),
    })
}
