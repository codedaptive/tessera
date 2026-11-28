//! `is_unfinished_index`: whether an index's build positively did not finish.

use std::path::Path;

use index::INDEX_STATE_KEY;
use store::location::{classify_db_file, DbFileKind};
use store::Store;

/// True when the build of the database file `db` positively did not finish: there is no file at `db` (a broken
/// symlink included), or the file is 0 bytes or a SQLite file with no store version (its build was killed before
/// its schema), or its `index_state` was read and is not "complete" (a killed build leaves "indexing"). A directory
/// is false. A file that is not SQLite is false: an encrypted index whose key can't be read looks the same, so it is
/// never taken for an unfinished one. A state that cannot be read (no permission, busy, a symlink to an existing
/// file, which `classify_db_file` and the reader both refuse, a store at another schema version) is false too. The
/// fork's `isUnfinishedIndex` and `readIndexState` (`4fdda779 seed.ts:237-274`), with two differences: a store at
/// another schema version is not read, so it is kept; and a SQLite file with no store version reads as unfinished,
/// where the fork reads its tables. The reader is dropped before this returns.
pub fn is_unfinished_index(db: &Path) -> bool {
    if matches!(db.try_exists(), Ok(false)) {
        return true;
    }
    if db.is_dir() {
        return false;
    }
    match classify_db_file(db) {
        Ok(DbFileKind::NoFile | DbFileKind::NoStoreVersion) => true,
        Ok(DbFileKind::StoreVersion(_)) => Store::open_reader(db).is_ok_and(|store| {
            store
                .metadata(INDEX_STATE_KEY)
                .is_ok_and(|state| state.as_deref() != Some("complete"))
        }),
        Ok(DbFileKind::NotSqlite) | Err(_) => false,
    }
}
