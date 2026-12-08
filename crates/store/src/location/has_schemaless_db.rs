//! `has_schemaless_db`: classify an incomplete database that init discards and rebuilds.

use std::path::Path;

use super::has_schemaless_db_in::has_schemaless_db_in;

/// Whether the data folder `CODEGRAPH_DIR` names (read on every call; a value that is not valid UTF-8 counts as
/// unset) holds an empty or schemaless database and no index: `has_schemaless_db_in` with that value.
pub fn has_schemaless_db(project_root: &Path) -> bool {
    has_schemaless_db_in(project_root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
