//! `Store::wal_size_bytes`: Kit statistics agree with the store's `-wal` file length after writes.

use super::test_wal::wal_path;
use crate::store::database::test_store::seeded;

#[test]
fn is_the_stores_wal_length_after_writes() {
    let (_dir, store) = seeded("wal-size-bytes");
    let expected = std::fs::metadata(wal_path(store.path())).unwrap().len();
    assert!(expected > 0);
    assert_eq!(store.wal_size_bytes(), expected);
}
