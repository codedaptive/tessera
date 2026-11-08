//! `has_foreign_db_file`: identify a nonempty database file SQLite refuses as NOTADB.

use std::path::Path;

use super::database_path::database_path;
use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;

/// True only when the Kit reports SQLite's NOTADB for a nonempty regular file. Unknown inspection failures
/// do not classify the file as foreign. The probe may switch a SQLite file to WAL, but never deletes it.
pub fn has_foreign_db_file(project_root: &Path) -> bool {
    let path = database_path(project_root);
    std::fs::metadata(&path).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.len() > 0
            && probe_schema(&path) == SchemaProbeResult::NotSqlite
    })
}
