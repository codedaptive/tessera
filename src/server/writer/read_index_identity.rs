//! Reading a project's index identity.

use super::IndexIdentity;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The `IndexIdentity` of the index at `project_root`, None when the folder or the database cannot be read
/// (no database yet). The database is read with one stat, so its identity and link count describe one file.
pub fn read_index_identity(project_root: &Path) -> Option<IndexIdentity> {
    let dir = project_root.join(".codegraph");
    let dir_meta = std::fs::metadata(&dir).ok()?;
    let db = std::fs::metadata(dir.join("codegraph.db")).ok()?;
    Some(IndexIdentity {
        dir_id: format!("{}:{}", dir_meta.dev(), dir_meta.ino()),
        db_id: format!("{}:{}", db.dev(), db.ino()),
        db_links: db.nlink(),
    })
}
