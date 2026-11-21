//! `CMacroRenameMemo::clear`: the index is kept from the first read until `clear`.

use super::c_macro_rename_memo::CMacroRenameMemo;
use ::resolve_base::context::MemoryContext;

fn files(header: &str, source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.h", header);
    ctx.add_file("a.c", source);
    ctx
}

#[test]
fn zut_rename_memo_keeps_the_first_read_until_cleared() {
    let mut memo = CMacroRenameMemo::default();
    let first = files("#define T Real\n", "#define U Other\n");
    assert!(memo.may_rename("T", "a.c", &first));
    assert!(memo.may_rename("U", "a.c", &first));
    // A context whose files changed: the memo still answers from its first read.
    let changed = files("\n", "\n");
    assert!(memo.may_rename("T", "a.c", &changed));
    assert!(memo.may_rename("U", "a.c", &changed));
    memo.clear();
    assert!(memo.headers.borrow().is_none());
    assert!(memo.sources.borrow().is_empty());
    assert!(!memo.may_rename("T", "a.c", &changed));
    assert!(!memo.may_rename("U", "a.c", &changed));
}
