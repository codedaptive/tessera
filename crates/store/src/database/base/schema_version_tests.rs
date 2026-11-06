//! `Store::schema_version`: the version under the store's kit id.

use crate::store::database::test_store::writer;
use crate::store::schema::STORE_SCHEMA_VERSION;

#[test]
fn is_the_current_version_after_open() {
    let (_dir, store) = writer("schema-version");
    assert_eq!(
        store.schema_version().expect("version"),
        STORE_SCHEMA_VERSION
    );
}
