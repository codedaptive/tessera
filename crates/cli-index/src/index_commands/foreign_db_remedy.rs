//! The remedy `init` prints after refusing a database file the store reports as foreign.

use ::shared::PROGRAM_NAME;
use std::path::Path;

/// The EE Kit's key file, kept beside the index it encrypts.
const KEY_FILE_NAME: &str = "db.key";

/// The Info line `init` prints after refusing a foreign database file in `data_dir`. The EE Kit keys an index with
/// `db.key` beside it, and with a lost key the store reports that index as foreign; moving or deleting
/// the file would destroy it. So when a `db.key` entry is present, the line says to restore the right key first;
/// otherwise it says to move or delete the file. It only stats the key's entry and opens no descriptor on the key or
/// the index: closing a descriptor on the index file would drop a live connection's POSIX locks.
pub(crate) fn foreign_db_remedy(data_dir: &Path) -> String {
    if std::fs::symlink_metadata(data_dir.join(KEY_FILE_NAME)).is_ok() {
        return format!(
            "It may be an encrypted index: restore the db.key it was made with in {} before moving or deleting that file, then run \"{PROGRAM_NAME} init\" again.",
            data_dir.display()
        );
    }
    format!("Move or delete that file, then run \"{PROGRAM_NAME} init\" again.")
}
