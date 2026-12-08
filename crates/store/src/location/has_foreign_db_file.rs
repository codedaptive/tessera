//! `has_foreign_db_file`: identify a nonempty database file SQLite refuses as NOTADB.

use std::path::Path;

use super::has_foreign_db_file_in::has_foreign_db_file_in;

/// Whether the database file in the data folder `CODEGRAPH_DIR` names (read on every call; a value that is not
/// valid UTF-8 counts as unset) is one SQLite refuses as NOTADB: `has_foreign_db_file_in` with that value.
pub fn has_foreign_db_file(project_root: &Path) -> bool {
    has_foreign_db_file_in(project_root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
