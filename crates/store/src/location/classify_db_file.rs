//! `classify_db_file`: say what is at a database path through the Kit's admission open, which writes nothing to
//! the file but crash recovery.

use std::path::Path;

use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::RowKey;
use persistence_kit::SqliteStorage;
use persistence_kit::Storage;
use persistence_kit::StorageError;

use crate::database::StoreError;
use crate::database::READER_BUSY_TIMEOUT_SECS;
use crate::schema::STORE_KIT_ID;

use super::db_file_kind::DbFileKind;

/// What is at `path`:
/// - `NoFile`: nothing, or a directory;
/// - `NotSqlite`: a nonempty regular file the Kit refused either for want of a readable install key (no plaintext
///   SQLite header, so the Kit takes it for an encrypted estate) or with SQLCipher's "file is not a database" (a key
///   that does not decode it);
/// - `NoStoreVersion`: a SQLite file, empty or not, with no version recorded for the store;
/// - `StoreVersion(n)`: a SQLite file recording version `n` for the store.
///
/// A path that is not valid UTF-8 is `InvalidPath`; every other failure, a busy file's among them, is the Kit's
/// error.
///
/// It opens through the Kit's admission open, which never creates the file, never mints or restores a key, does not
/// switch to WAL and does not checkpoint on close; an empty `-wal` and a `-shm` may appear beside a WAL file. The one
/// write to the main file is SQLite's crash recovery: a hot `-journal` left by a crashed writer is rolled back into
/// the main file by the first read, as any open does. The storage is dropped without being activated. It opens no
/// descriptor of its own on the file: only the admission's SQLite connection, whose header read goes through that
/// connection's own descriptor and whose close SQLite defers while another connection in this process holds locks,
/// plus `lstat`. Closing any other descriptor on the file would drop every POSIX lock this process holds on it, a live
/// writer's included.
pub fn classify_db_file(path: &Path) -> Result<DbFileKind, StoreError> {
    let text = path.to_str().ok_or_else(|| StoreError::InvalidPath {
        path: path.to_path_buf(),
    })?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs: READER_BUSY_TIMEOUT_SECS,
    };
    match SqliteStorage::admit(EstateConfiguration::new(RowKey::nil(), backend)) {
        Ok(None) => Ok(DbFileKind::NoFile),
        Ok(Some(storage)) => match storage.current_schema_version_for(STORE_KIT_ID) {
            Ok(0) => Ok(DbFileKind::NoStoreVersion),
            Ok(version) => Ok(DbFileKind::StoreVersion(version)),
            Err(error) => Err(StoreError::Kit(error)),
        },
        Err(error) => refused(error, path),
    }
}

/// `NotSqlite` when the admission refused a nonempty regular file at `path` for want of a readable install key or
/// with SQLCipher's "file is not a database"; otherwise the Kit's error. The file is only `lstat`ed.
fn refused(error: StorageError, path: &Path) -> Result<DbFileKind, StoreError> {
    let nonempty_file = std::fs::symlink_metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0);
    let key_unreadable = matches!(
        &error,
        StorageError::BackendUnavailable { reason } if reason.contains("install key")
    );
    let error = StoreError::Kit(error);
    if nonempty_file && (key_unreadable || error.is_not_a_database()) {
        return Ok(DbFileKind::NotSqlite);
    }
    Err(error)
}
