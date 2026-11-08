//! `probe_schema`: inspect the store version through PersistenceKit.

use std::path::Path;

use persistence_kit::Storage;

use crate::database::kit_storage;
use crate::database::READER_BUSY_TIMEOUT_SECS;
use crate::schema::STORE_KIT_ID;

use super::schema_probe_result::SchemaProbeResult;

/// The Kit uses SQLite's own descriptors, so a live connection's POSIX locks survive this connection's close.
/// The Kit refuses symlinked paths and switches non-WAL SQLite files to WAL, a known difference (S-49).
/// Version 0 means no store version could be read, not proof of no schema: the Kit also returns 0 on read failure.
/// Check for an existing file first because the Kit would create a missing one; a concurrent removal after the
/// check can still leave a new file. The probe never deletes the file.
pub(super) fn probe_schema(path: &Path) -> SchemaProbeResult {
    if !path.is_file() {
        return SchemaProbeResult::Unknown;
    }
    match kit_storage(path, READER_BUSY_TIMEOUT_SECS) {
        Err(error) if error.is_not_a_database() => SchemaProbeResult::NotSqlite,
        Err(_) => SchemaProbeResult::Unknown,
        Ok(storage) => match storage.current_schema_version_for(STORE_KIT_ID) {
            Ok(0) => SchemaProbeResult::NoSchema,
            Ok(_) => SchemaProbeResult::Schema,
            Err(_) => SchemaProbeResult::Unknown,
        },
    }
}
