//! `Store::metadata`: an unset key is `None`.

use super::test_store::writer;

#[test]
fn an_unset_key_is_none() {
    let (_dir, store) = writer("metadata");
    assert_eq!(store.metadata("missing").expect("read"), None);
}
