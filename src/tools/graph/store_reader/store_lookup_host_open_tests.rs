//! `StoreLookupHost::open`: a host over an existing index; no index is the store's error.

use crate::store::StoreError;
use crate::tools::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

#[test]
fn opens_over_an_index_with_nothing_loaded_yet() {
    let index = TestIndex::new("host-open", &[], &[], &[]);
    let host = StoreLookupHost::open(&index.folder().join("tessera.db"), SearchOptions::default())
        .unwrap();
    let state = host.search.lock().unwrap();
    assert!(state.1.is_none());
}

#[test]
fn a_missing_index_is_no_index() {
    let index = TestIndex::new("host-open-missing", &[], &[], &[]);
    let opened = StoreLookupHost::open(&index.folder().join("absent.db"), SearchOptions::default());
    assert!(matches!(opened, Err(StoreError::NoIndex { .. })));
}
