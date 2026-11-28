//! `admit_sidecar_storage`: a read-only PersistenceKit SQLite connection on an existing sidecar file.

use std::path::Path;

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage};

/// A connection to the existing file at `path` with SQLite's busy timeout set to `busy_timeout_secs`, through the
/// Kit's `SqliteStorage::admit`: `Ok(None)` when nothing is at the path or it vanished before the open; the file is
/// never created. Every read works and every write refuses (the reader never calls `activate`). No cache-size or
/// temp-store setting is configured because `admit` applies neither.
pub(super) fn admit_sidecar_storage(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<Option<SqliteStorage>, String> {
    let text = path
        .to_str()
        .ok_or_else(|| format!("search sidecar: {} is not UTF-8", path.display()))?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs,
    };
    SqliteStorage::admit(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(|err| format!("search sidecar: opening {}: {err}", path.display()))
}
