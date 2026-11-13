use super::{go_local_decl, GoScopes};
use ::resolve_base::context::MemoryContext;

#[test]
fn clear_discards_the_cached_file_index() {
    // Fork name-matcher.ts:3410-3421; clear is this port's cache-reset contract.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("f.go", "func f() {\n old := f()\n use(old)\n}\n");
    let mut memo = GoScopes::default();
    let old = memo.index(&ctx, "f.go").unwrap();
    assert!(go_local_decl(&old, "old", 3, 1).is_some());
    ctx.add_disk_file("f.go", "func f() {\n new := f()\n use(new)\n}\n");
    memo.clear();
    let new = memo.index(&ctx, "f.go").unwrap();
    assert!(go_local_decl(&new, "old", 3, 1).is_none());
    assert!(go_local_decl(&new, "new", 3, 1).is_some());
}
