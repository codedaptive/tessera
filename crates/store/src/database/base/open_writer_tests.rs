//! `Store::open_writer`: creates the file and folder, records the version, reopens.

use crate::store::database::test_store::writer;
use crate::store::database::Store;
use crate::store::schema::STORE_SCHEMA_VERSION;

#[test]
fn creates_the_file_and_its_folder_and_records_the_version() {
    let (dir, store) = writer("writer-create");
    assert!(dir.join(".codegraph/tessera.db").is_file());
    assert_eq!(
        store.schema_version().expect("version"),
        STORE_SCHEMA_VERSION
    );
}

#[test]
fn reopens_an_existing_store() {
    let (dir, store) = writer("writer-reopen");
    store.close().expect("close");
    let again = Store::open_writer(&dir.join(".codegraph/tessera.db")).expect("reopen");
    assert_eq!(
        again.schema_version().expect("version"),
        STORE_SCHEMA_VERSION
    );
}
