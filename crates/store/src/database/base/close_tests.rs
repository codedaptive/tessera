//! `Store::close`: closing a store reports the Kit's success.

use crate::store::database::test_store::writer;

#[test]
fn closes_cleanly() {
    let (_dir, store) = writer("close");
    assert!(store.close().is_ok());
}
