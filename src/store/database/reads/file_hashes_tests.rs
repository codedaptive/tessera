//! `Store::file_hashes`: path and hash pairs by path.

use crate::store::database::test_store::seeded;

#[test]
fn lists_each_path_with_its_hash() {
    let (_dir, store) = seeded("file-hashes");
    let expected = [
        ("a.ts".to_string(), "ha".to_string()),
        ("b.ts".to_string(), "hb".to_string()),
    ];
    assert_eq!(store.file_hashes().expect("read"), expected);
}
