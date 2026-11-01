//! `probe_schema`: the narrowly authorized read-only SQLite schema adapter (S-19).

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, Error, ErrorCode, OpenFlags};

use super::schema_probe_result::SchemaProbeResult;

/// Inspect through SQLite itself, never through a separate file/header descriptor: closing any
/// such descriptor could release this process's existing writer's POSIX locks. PersistenceKit's
/// constructor unconditionally switches journal mode, so this adapter uses its same SQLite binding
/// with READ_ONLY instead. The local connection is dropped on every return path.
pub(super) fn probe_schema(path: &Path) -> SchemaProbeResult {
    let inspect = || -> rusqlite::Result<()> {
        let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        // Hot path resolution must not wait for a writer; contention is an unknown result.
        connection.busy_timeout(Duration::ZERO)?;
        connection.query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'nodes'",
            [],
            |_| Ok(()),
        )
    };
    match inspect() {
        Ok(()) => SchemaProbeResult::Schema,
        Err(Error::QueryReturnedNoRows) => SchemaProbeResult::NoSchema,
        Err(error) if error.sqlite_error_code() == Some(ErrorCode::NotADatabase) => {
            SchemaProbeResult::NotSqlite
        }
        Err(_) => SchemaProbeResult::Unknown,
    }
}
