use persistence_kit::Storage;

use super::terms_with_prefix::terms_with_prefix;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::add_terms::add_terms;
use crate::tools::search::corpus::search_schema::search_schema;
use crate::tools::search::corpus::sidecar_storage::sidecar_storage;

#[test]
fn the_range_holds_every_term_with_the_prefix_even_past_the_basic_plane() {
    let dir = TempDir::new("terms-with-prefix");
    let storage = sidecar_storage(&dir.join("tessera-search.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    let rows = rows.as_ref();
    let terms: Vec<String> = ["ab", "abc", "ab\u{FFFF}", "ab\u{10FFFD}z", "abd", "ac", "a"]
        .iter()
        .map(|t| t.to_string())
        .collect();
    add_terms(rows, &terms).unwrap();
    assert_eq!(
        terms_with_prefix(rows, "ab").unwrap(),
        ["ab", "abc", "abd", "ab\u{FFFF}", "ab\u{10FFFD}z"]
    );
    assert_eq!(terms_with_prefix(rows, "abc").unwrap(), ["abc"]);
    assert!(terms_with_prefix(rows, "b").unwrap().is_empty());
}
