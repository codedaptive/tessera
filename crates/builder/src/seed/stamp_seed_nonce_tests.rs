//! Tests of `stamp_seed_nonce`: unit cases.

use repo_state::git::temp_dir;
use store::{location::database_path, Store};
use super::stamp_seed_nonce;

#[test]
fn s124_stamp_missing_file_errors_without_creating_it() {
    let root = temp_dir("nonce-missing");
    let path = root.join("missing.db");
    assert!(stamp_seed_nonce(&path).is_err());
    assert!(!path.exists());
}

#[test]
fn rit_s124_stamp_writes_lowercase_hex_nonce_and_replaces_it() {
    let root = temp_dir("nonce-stamp");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    store.set_metadata("fixture", "value", 1).unwrap();
    drop(store);
    let first = stamp_seed_nonce(&db).unwrap();
    assert_eq!(first.len(), 32);
    assert!(first.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    let store = Store::open_writer(&db).unwrap();
    assert_eq!(store.metadata("seed_nonce").unwrap(), Some(first.clone()));
    assert!(store.copied_in().unwrap());
    drop(store);
    // The main file alone, without its -wal, carries both rows: a seed links only that file into place.
    let alone_root = temp_dir("nonce-main-alone");
    let alone = alone_root.join("alone.db");
    std::fs::copy(&db, &alone).unwrap();
    let store = Store::open_writer(&alone).unwrap();
    assert_eq!(store.metadata("seed_nonce").unwrap(), Some(first.clone()));
    assert!(store.copied_in().unwrap());
    drop(store);
    let second = stamp_seed_nonce(&db).unwrap();
    assert_eq!(second.len(), 32);
    assert!(second.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    assert_ne!(first, second);
    let store = Store::open_writer(&db).unwrap();
    assert_eq!(store.metadata("seed_nonce").unwrap(), Some(second));
}
