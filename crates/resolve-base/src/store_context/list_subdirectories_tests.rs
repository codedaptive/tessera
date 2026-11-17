//! `list_subdirectories`: directories only; nothing for a missing folder or a file. The sort is not proved here: a
//! filesystem may list names in order already, and on an APFS run the expected `["a", "b"]` passed without it.
//! Accepted for this order (Kong #1, Orc #12490) because the replaced test had the same APFS gap; the seam and a
//! red-first zut_ for the sort belong to the order resolve-base-list-subdirectories-seam.

use super::list_subdirectories::list_subdirectories;
use ::shared::test_support::TempDir;

#[test]
fn zut_list_subdirectories_only_directories() {
    let temp = TempDir::new("list-subdirectories");
    std::fs::create_dir(temp.join("b")).unwrap();
    std::fs::write(temp.join("b/x.ts"), "").unwrap();
    std::fs::create_dir(temp.join("a")).unwrap();
    std::fs::write(temp.join("a/y.ts"), "").unwrap();
    std::fs::write(temp.join("top.ts"), "").unwrap();
    assert_eq!(list_subdirectories(&temp.path), ["a", "b"]);
    assert!(list_subdirectories(&temp.join("top.ts")).is_empty());
    assert!(list_subdirectories(&temp.join("missing")).is_empty());
}
