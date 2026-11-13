use super::SeedError;
use std::path::PathBuf;
use store::StoreError;

#[test]
fn a_store_error_becomes_store_carrying_its_message() {
    let error = StoreError::NoIndex { path: PathBuf::from("/no/such/tessera.db") };
    match SeedError::from(error) {
        SeedError::Store(message) => assert_eq!(message, "no index at /no/such/tessera.db"),
        other => panic!("expected Store, got {other:?}"),
    }
}
