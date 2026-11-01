//! `StoreContext::disk_path`: `""` is the root; a relative path is joined under it.

use super::StoreContext;
use crate::resolve::test_support::TempStore;

#[test]
fn the_empty_path_is_the_root_and_others_join_under_it() {
    let t = TempStore::new("disk-path");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.disk_path(""), t.root());
    assert_eq!(ctx.disk_path("src/a.ts"), t.root().join("src").join("a.ts"));
}
