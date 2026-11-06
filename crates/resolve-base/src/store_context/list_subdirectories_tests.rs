//! `list_subdirectories`: directories only, sorted; nothing for a missing folder or a file.

use super::list_subdirectories::list_subdirectories;
use crate::resolve::test_support::TempStore;

#[test]
fn lists_only_directories_sorted() {
    let t = TempStore::new("list-subdirectories");
    t.write("b/x.ts", "");
    t.write("a/y.ts", "");
    t.write("top.ts", "");
    let root = t.root();
    assert_eq!(list_subdirectories(&root), ["a", "b"]);
    assert!(list_subdirectories(&root.join("top.ts")).is_empty());
    assert!(list_subdirectories(&root.join("missing")).is_empty());
}
