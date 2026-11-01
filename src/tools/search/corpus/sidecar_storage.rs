//! `sidecar_storage`: a PersistenceKit SQLite connection on one of the sidecar's files.

use std::path::Path;

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage};

/// A connection to `path` with SQLite's busy timeout set to `busy_timeout_secs`, in the Kit's default configuration
/// (plaintext, no row cache; the SQLite backend ignores the estate id). The Kit creates a missing file and puts every
/// file it opens in WAL mode, so a reader checks the file exists before calling this; every file the writer leaves
/// is already in WAL mode, so a reader's connection changes nothing.
pub(super) fn sidecar_storage(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<SqliteStorage, String> {
    let text = path
        .to_str()
        .ok_or_else(|| format!("search sidecar: {} is not UTF-8", path.display()))?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs,
    };
    SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(|err| format!("search sidecar: opening {}: {err}", path.display()))
}
