//! `has_key_refused_db_file`: identify a nonempty database file the Kit refuses to open over an estate key.

use std::path::Path;

use crate::database::kit_refused_foreign_file;
use crate::database::kit_storage;
use crate::database::StoreError;
use crate::database::READER_BUSY_TIMEOUT_SECS;

use super::database_path::database_path;

/// True only when the project's database file is a nonempty, readable regular file that the Kit refused to open
/// over an estate key ("estate key ..." or "install key ..."). SQLite's own NOTADB carries no key text, so it
/// answers false, as does any other open failure and a successful open.
///
/// On the EE Kit a nonempty file without SQLite's header and an encrypted index whose `db.key` is lost answer the
/// same: the Kit cannot tell them apart. This is a question beside `has_foreign_db_file`, not a classification.
///
/// A missing or empty file answers false without opening it: the Kit would create a missing file, and on an empty
/// one it switches to WAL and writes a page. It opens no descriptor of its own on the file, only the Kit's SQLite
/// connection, whose close SQLite defers while a live connection holds locks, plus `stat` and `access`; so a live
/// writer's POSIX locks survive. It inherits the Kit's key custody: when a backup record for the folder exists, the
/// Kit's open can restore `db.key` beside the file.
pub fn has_key_refused_db_file(project_root: &Path) -> bool {
    let path = database_path(project_root);
    if !std::fs::metadata(&path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    match kit_storage(&path, READER_BUSY_TIMEOUT_SECS) {
        Err(StoreError::Kit(error)) => kit_refused_foreign_file(&error, &path),
        _ => false,
    }
}
