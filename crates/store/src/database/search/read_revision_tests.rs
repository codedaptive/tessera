//! `read_revision`: absent, a stored count, and text that is not one.

use crate::store::database::search::read_revision::read_revision;
use crate::store::database::search::revision_key::REVISION_KEY;
use crate::store::database::test_store::writer;
use crate::store::database::StoreError;
use crate::store::row::RowError;

#[test]
fn reads_none_when_absent_and_the_stored_count_when_set() {
    let (_dir, store) = writer("read-revision");
    assert_eq!(read_revision(store.rows().as_ref()).expect("read"), None);
    store.set_metadata(REVISION_KEY, "42", 1).expect("set");
    assert_eq!(
        read_revision(store.rows().as_ref()).expect("read"),
        Some(42)
    );
}

#[test]
fn text_that_is_not_a_count_is_an_error() {
    let (_dir, store) = writer("read-revision-bad");
    store.set_metadata(REVISION_KEY, "-3", 1).expect("set");
    assert!(matches!(
        read_revision(store.rows().as_ref()),
        Err(StoreError::Row(RowError::UnknownValue { column: "value", ref value })) if value == "-3"
    ));
}
