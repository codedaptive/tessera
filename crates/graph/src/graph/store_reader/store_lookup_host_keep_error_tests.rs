//! `StoreLookupHost::keep_error`: only the first search error is kept.

use crate::tools::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

#[test]
fn a_later_error_does_not_replace_the_kept_one() {
    let index = TestIndex::new("host-keep-error", &[], &[], &[]);
    let host = StoreLookupHost::open(&index.folder().join("tessera.db"), SearchOptions::default())
        .unwrap();
    host.keep_error("first".into());
    host.keep_error("second".into());
    assert_eq!(host.search_error.lock().unwrap().as_deref(), Some("first"));
}
