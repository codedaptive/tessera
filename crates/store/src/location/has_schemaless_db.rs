//! `has_schemaless_db`: classify an incomplete database that init may repair in place.

use std::path::Path;

use super::database_path::database_path;
use super::is_initialized::is_initialized;
use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;

/// True for an empty database file or a SQLite file whose store version the Kit reads as 0, provided the
/// project is not initialized. The probe may switch a SQLite file to WAL; never deletes or repairs the schema.
pub fn has_schemaless_db(project_root: &Path) -> bool {
    let path = database_path(project_root);
    let Ok(metadata) = std::fs::metadata(&path) else {
        return false;
    };
    if !metadata.is_file() || is_initialized(project_root) {
        return false;
    }
    metadata.len() == 0 || probe_schema(&path) == SchemaProbeResult::NoSchema
}
