use persistence_kit::Storage;

use super::read_search_meta::read_search_meta;
use super::search_meta::SearchMeta;
use super::search_schema::search_schema;
use super::sidecar_storage::sidecar_storage;
use super::write_search_meta::write_search_meta;
use crate::shared::test_support::TempDir;

#[test]
fn the_row_written_is_the_row_read_and_a_second_write_replaces_it() {
    let dir = TempDir::new("search-meta");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), None);
    let mut meta = SearchMeta {
        documents: 3,
        total_tokens: 40,
        base_generation: 2,
        delta_generation: 5,
        delta_pads: 1,
        store_revision: None,
    };
    write_search_meta(rows.as_ref(), &meta).unwrap();
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), Some(meta));
    meta.delta_generation = 6;
    meta.store_revision = Some(i64::MAX as u64);
    write_search_meta(rows.as_ref(), &meta).unwrap();
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), Some(meta));
    assert_eq!(rows.count("search_meta", None).unwrap(), 1);
}

#[test]
fn a_store_revision_past_sqlites_integers_is_refused_and_writes_nothing() {
    let dir = TempDir::new("search-meta-huge");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    let meta = SearchMeta {
        store_revision: Some(i64::MAX as u64 + 1),
        ..SearchMeta::default()
    };
    let err = write_search_meta(rows.as_ref(), &meta).unwrap_err();
    assert!(err.contains("store revision"), "{err}");
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), None);
}
