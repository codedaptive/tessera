use super::open_writer_handles::open_writer_handles;
use super::write_base_tables::write_base_tables;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_meta::SearchMeta;

fn tokens(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

#[test]
fn the_tables_become_exactly_the_rebuilds_rows_and_totals() {
    let dir = TempDir::new("write-base-tables");
    let sidecar = dir.join("tessera-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    let rows = handles.rows.as_ref();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired))
        .unwrap();
    let old = SearchMeta {
        delta_generation: 7,
        store_revision: Some(9),
        ..SearchMeta::default()
    };
    let docs = [
        ("n1", "a.ts", tokens("get user")),
        ("n2", "b.ts", tokens("set user name")),
    ];

    let meta = write_base_tables(&*handles.storage, &docs, 4, old).unwrap();

    let expected = SearchMeta {
        documents: 2,
        total_tokens: 5,
        base_generation: 4,
        delta_generation: 8,
        store_revision: None,
    };
    assert_eq!(meta, expected);
    assert_eq!(meta_of(&sidecar), Some(expected));
    let ids: Vec<(String, i64)> = docs_of(&sidecar).into_iter().map(|d| (d.0, d.3)).collect();
    assert_eq!(ids, [("n1".to_string(), 0), ("n2".to_string(), 0)]);
}

fn memory_storage() -> persistence_kit::inmemory::InMemoryStorage {
    use persistence_kit::{RowKey, Storage};
    let storage = persistence_kit::inmemory::InMemoryStorage::with_estate(RowKey::nil());
    storage.open(&crate::search::corpus::search_schema::search_schema()).unwrap();
    storage
}

#[test]
fn zut_rebuild_replaces_rows_and_writes_totals() {
    use persistence_kit::{Storage, TypedValue};
    let storage = memory_storage();
    let rows = storage.row_store();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired)).unwrap();
    let old = SearchMeta { delta_generation: 7, store_revision: Some(9), ..SearchMeta::default() };
    let docs = [("n1", "a.ts", tokens("get user")), ("n2", "b.ts", tokens("set user name"))];
    let meta = write_base_tables(&storage, &docs, 4, old).unwrap();
    let expected = SearchMeta { documents: 2, total_tokens: 5, base_generation: 4, delta_generation: 8, store_revision: None };
    assert_eq!(meta, expected);
    assert_eq!(crate::search::corpus::read_search_meta::read_search_meta(rows.as_ref()).unwrap(), Some(expected));
    let found = rows.query("search_docs", None, &[], None, None).unwrap();
    assert_eq!(found.len(), 2);
    for (id, file, length) in [("n1", "a.ts", 2), ("n2", "b.ts", 3)] {
        let row = found.iter().find(|row| row.get("node_id") == Some(&TypedValue::Text(id.to_string()))).unwrap();
        assert_eq!(row.get("file_path"), Some(&TypedValue::Text(file.to_string())));
        assert_eq!(row.get("length"), Some(&TypedValue::Int(length)));
        assert_eq!(row.get("tier"), Some(&TypedValue::Int(0)));
    }
}

#[test]
fn zut_rebuild_failure_rolls_back_rows_and_meta() {
    use persistence_kit::{Storage, TypedValue};
    let storage = memory_storage();
    let rows = storage.row_store();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired)).unwrap();
    let old = SearchMeta { documents: 1, total_tokens: 3, base_generation: 2, delta_generation: 7, store_revision: Some(9) };
    crate::search::corpus::write_search_meta::write_search_meta(rows.as_ref(), &old).unwrap();
    let docs = [("duplicate", "a.ts", tokens("get user")), ("duplicate", "b.ts", tokens("set user name"))];
    let error = write_base_tables(&storage, &docs, 4, old).unwrap_err();
    assert!(error.starts_with("search sidecar: rebuild: "), "{error}");
    let found = rows.query("search_docs", None, &[], None, None).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].get("node_id"), Some(&TypedValue::Text("stale".into())));
    assert_eq!(found[0].get("file_path"), Some(&TypedValue::Text("x.ts".into())));
    assert_eq!(found[0].get("length"), Some(&TypedValue::Int(3)));
    assert_eq!(found[0].get("tier"), Some(&TypedValue::Int(2)));
    assert_eq!(crate::search::corpus::read_search_meta::read_search_meta(rows.as_ref()).unwrap(), Some(old));
}
