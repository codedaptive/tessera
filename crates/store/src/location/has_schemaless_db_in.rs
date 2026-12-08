//! `has_schemaless_db_in`: classify an incomplete database that init discards and rebuilds, for a given data-folder
//! name.

use std::path::Path;

use super::database_path_in::database_path_in;
use super::is_initialized_in::is_initialized_in;
use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;

/// True for an empty database file or a SQLite file whose store version the Kit reads as 0, in the data folder
/// `folder` names (as `CODEGRAPH_DIR` would carry it; see `database_path_in`), provided that folder is not
/// initialized. The probe may switch a SQLite file to WAL; never deletes or repairs the schema.
pub fn has_schemaless_db_in(project_root: &Path, folder: Option<&str>) -> bool {
    let path = database_path_in(project_root, folder);
    let Ok(metadata) = std::fs::metadata(&path) else {
        return false;
    };
    if !metadata.is_file() || is_initialized_in(project_root, folder) {
        return false;
    }
    metadata.len() == 0 || probe_schema(&path) == SchemaProbeResult::NoSchema
}
