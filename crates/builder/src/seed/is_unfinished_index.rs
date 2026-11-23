//! `is_unfinished_index`: whether an index's build positively did not finish.

use std::io::Read;
use std::path::Path;

use index::INDEX_STATE_KEY;
use store::{Store, StoreError};

/// The 16 bytes every SQLite database file begins with.
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// True when the build of the database file `db` positively did not finish: its `index_state` was read and is not
/// "complete" (a killed build leaves "indexing"), or there is no file at `db`, or the file is 0 bytes or a SQLite
/// file whose store version reads 0 (its build was killed before its schema). A state that cannot be read (no
/// permission, busy, a file the store refuses, a store at another schema version) is never taken for an unfinished
/// one. The fork's `isUnfinishedIndex` and `readIndexState` (`4fdda779 seed.ts:237-274`), with two
/// differences: a store at another schema version is not read, so it is kept; and a SQLite file whose header is
/// valid but which has no store version reads as unfinished, where the fork reads its tables. The reader is
/// dropped before this returns.
pub fn is_unfinished_index(db: &Path) -> bool {
    if matches!(db.try_exists(), Ok(false)) {
        return true;
    }
    match Store::open_reader(db) {
        Ok(store) => match store.metadata(INDEX_STATE_KEY) {
            Ok(state) => state.as_deref() != Some("complete"),
            Err(_) => false,
        },
        Err(StoreError::SchemaVersion { found: 0, .. }) => is_empty_database(db),
        Err(_) => false,
    }
}

/// Whether `db` is 0 bytes or begins with the SQLite header: an empty database rather than a file that is not one.
fn is_empty_database(db: &Path) -> bool {
    let Ok(file) = std::fs::File::open(db) else {
        return false;
    };
    let mut head = Vec::with_capacity(SQLITE_HEADER.len());
    file.take(16)
        .read_to_end(&mut head)
        .is_ok_and(|_| head.is_empty() || head == SQLITE_HEADER)
}
