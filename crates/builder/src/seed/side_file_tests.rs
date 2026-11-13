use super::side_file::side_file;
use std::path::{Path, PathBuf};

#[test]
fn appends_the_suffix_to_the_file_name() {
    let db = Path::new("/work/tree/.codegraph/tessera.db");
    assert_eq!(side_file(db, "-wal"), PathBuf::from("/work/tree/.codegraph/tessera.db-wal"));
    assert_eq!(side_file(db, "-shm"), PathBuf::from("/work/tree/.codegraph/tessera.db-shm"));
    assert_eq!(side_file(db, "-journal"), PathBuf::from("/work/tree/.codegraph/tessera.db-journal"));
}
