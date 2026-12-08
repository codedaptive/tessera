//! `is_initialized_in`: distinguish an index schema from an incomplete or foreign database file, for a given
//! data-folder name.

use std::path::Path;

use super::database_path_in::database_path_in;
use super::has_code_graph_schema::has_code_graph_schema;

/// Whether the data folder `folder` names (as `CODEGRAPH_DIR` would carry it; see `database_path_in`) is a
/// directory and its database is a file of at least 100 bytes with a nonzero store version or an unknown
/// inspection result. NOTADB or version 0 (including a failed read) is false. The probe may switch a SQLite file
/// to WAL; never deletes it. The answer is memoized by database path, mtime and size, without an owned file
/// descriptor.
pub fn is_initialized_in(project_root: &Path, folder: Option<&str>) -> bool {
    let path = database_path_in(project_root, folder);
    if !path.parent().is_some_and(Path::is_dir) {
        return false;
    }
    std::fs::metadata(&path).is_ok_and(|metadata| has_code_graph_schema(&path, &metadata))
}
