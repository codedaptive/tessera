use persistence_kit::Storage;

use super::add_terms::add_terms;
use super::corpus_test_support::terms_of;
use super::search_schema::search_schema;
use super::sidecar_storage::sidecar_storage;
use crate::shared::test_support::TempDir;

#[test]
fn a_term_already_there_stays_once() {
    let dir = TempDir::new("add-terms");
    let sidecar = dir.join("tessera-search.db");
    let storage = sidecar_storage(&sidecar, 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    let first = ["get".to_string(), "user".to_string()];
    let second = ["user".to_string(), "name".to_string()];
    add_terms(rows.as_ref(), &first).unwrap();
    add_terms(rows.as_ref(), &second).unwrap();
    assert_eq!(terms_of(&sidecar), ["get", "name", "user"]);
}
