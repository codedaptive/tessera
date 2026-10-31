//! `kit_storage`: a PersistenceKit SQLite connection on the index file.

use std::path::Path;

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage};

use super::kit_error::kit_error;
use super::store_error::StoreError;

/// A connection to `path` with SQLite's busy timeout set to `busy_timeout_secs`. The Kit creates a missing file
/// (and its folder), so a reader checks the file exists first. The configuration is the Kit's default: plaintext,
/// no row cache. The estate id is unused by the SQLite backend and left nil.
pub(super) fn kit_storage(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<SqliteStorage, StoreError> {
    let text = path.to_str().ok_or_else(|| StoreError::InvalidPath {
        path: path.to_path_buf(),
    })?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs,
    };
    SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(|err| kit_error(err, path))
}
