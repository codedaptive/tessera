//! `is_initialized`: distinguish an index schema from an incomplete or foreign database file.

use std::path::Path;

use super::database_path::database_path;
use super::has_code_graph_schema::has_code_graph_schema;

/// Whether this project's data folder is a directory and its database is a file of at least 100
/// bytes containing a `nodes` table. SQLite NOTADB is false; other inspection failures are true.
/// The schema answer is memoized by database path, mtime and size, without an owned file descriptor.
pub fn is_initialized(project_root: &Path) -> bool {
    let path = database_path(project_root);
    if !path.parent().is_some_and(Path::is_dir) {
        return false;
    }
    std::fs::metadata(&path).is_ok_and(|metadata| has_code_graph_schema(&path, &metadata))
}
