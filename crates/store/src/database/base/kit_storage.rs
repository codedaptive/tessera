//! `kit_storage`: a PersistenceKit SQLite connection on the index file.

use std::path::Path;

use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::RowKey;
use persistence_kit::SqliteStorage;

use crate::database::base::kit_open_error::kit_open_error;
use crate::database::base::store_error::StoreError;

/// A connection to `path` with SQLite's busy timeout set to `busy_timeout_secs`. The Kit creates a missing file
/// (and its folder), so a reader and the probe check the file exists first. The configuration is the Kit's default:
/// no key configured and no row cache, so a new file is plaintext unless the EE Kit finds `<folder>/db.key`, which
/// it uses to key it. The estate id is unused by the SQLite backend and left nil.
///
/// An open failure becomes a `StoreError` through `kit_open_error`.
pub(crate) fn kit_storage(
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
        .map_err(|err| kit_open_error(err, path))
}
