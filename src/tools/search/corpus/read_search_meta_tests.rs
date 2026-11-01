use std::collections::BTreeMap;

use persistence_kit::{Storage, TypedValue};

use super::read_search_meta::read_search_meta;
use super::search_schema::search_schema;
use super::sidecar_storage::sidecar_storage;
use crate::shared::test_support::TempDir;

#[test]
fn a_sidecar_without_the_row_has_no_meta() {
    let dir = TempDir::new("search-meta-none");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    assert_eq!(
        read_search_meta(storage.row_store().as_ref()).unwrap(),
        None
    );
}

#[test]
fn a_column_of_another_type_is_an_error_naming_the_table() {
    let dir = TempDir::new("search-meta-bad");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let int = TypedValue::Int;
    let values = BTreeMap::from([
        ("id".to_string(), int(1)),
        ("documents".to_string(), TypedValue::Text("many".into())),
        ("total_tokens".to_string(), int(0)),
        ("base_generation".to_string(), int(0)),
        ("delta_generation".to_string(), int(0)),
        ("delta_pads".to_string(), int(0)),
    ]);
    let rows = storage.row_store();
    rows.insert("search_meta", values).unwrap();
    let err = read_search_meta(rows.as_ref()).unwrap_err();
    // The Kit refuses the text in a declared integer column, or hands it back and `row_int` refuses it.
    assert!(err.contains("search_meta"), "{err}");
}
