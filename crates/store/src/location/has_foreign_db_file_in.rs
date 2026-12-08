//! `has_foreign_db_file_in`: identify a nonempty database file SQLite refuses as NOTADB, for a given data-folder
//! name.

use std::path::Path;

use super::database_path_in::database_path_in;
use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;

/// True only when the Kit reports SQLite's NOTADB for a nonempty regular database file in the data folder
/// `folder` names (as `CODEGRAPH_DIR` would carry it; see `database_path_in`). Unknown inspection failures do not
/// classify the file as foreign. The probe may switch a SQLite file to WAL, but never deletes it.
pub fn has_foreign_db_file_in(project_root: &Path, folder: Option<&str>) -> bool {
    let path = database_path_in(project_root, folder);
    std::fs::metadata(&path).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.len() > 0
            && probe_schema(&path) == SchemaProbeResult::NotSqlite
    })
}
