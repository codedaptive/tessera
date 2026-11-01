//! `stat_index`: stat an index's files.

use std::path::Path;
use std::time::UNIX_EPOCH;

use super::index_stat::IndexStat;

/// The stat of the index database at `db_path` and of its `-wal` file beside it (SQLite's name for it). A file that
/// is missing or cannot be stat'ed reads as size 0 with no time; nothing is opened or created.
pub fn stat_index(db_path: &Path) -> IndexStat {
    let mut wal = db_path.as_os_str().to_owned();
    wal.push("-wal");
    let (db_bytes, db_modified_ms) = stat_file(db_path);
    let (wal_bytes, wal_modified_ms) = stat_file(Path::new(&wal));
    IndexStat {
        db_bytes,
        db_modified_ms,
        wal_bytes,
        wal_modified_ms,
    }
}

fn stat_file(path: &Path) -> (u64, Option<i64>) {
    let Ok(meta) = std::fs::metadata(path) else {
        return (0, None);
    };
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .and_then(|d| i64::try_from(d.as_millis()).ok());
    (meta.len(), modified)
}
