//! `is_unfinished_index`: whether an index's build positively died before its schema.

use std::path::Path;

use store::location::{classify_db_file, DbFileKind};

/// True when the build of the database file `db` positively died before its schema: there is no file at `db` (a
/// broken symlink included), or the file is 0 bytes or a SQLite file with no store version. Every file with a store
/// schema is false, whatever its build state: it is kept and held, and the catch-up judges its completeness from its
/// own completion mark (`Store::own_completion`). A directory is false. A file that is not SQLite is false: an
/// encrypted index whose key can't be read looks the same, so it is never taken for an unfinished one. A file
/// `classify_db_file` cannot classify (no permission, busy, a symlink to an existing file) is false too.
pub fn is_unfinished_index(db: &Path) -> bool {
    if matches!(db.try_exists(), Ok(false)) {
        return true;
    }
    if db.is_dir() {
        return false;
    }
    matches!(classify_db_file(db), Ok(DbFileKind::NoFile | DbFileKind::NoStoreVersion))
}
