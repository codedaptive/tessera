//! `CMacroRenameMemo::may_rename`: a rename any header writes, or the asking source file itself (fork
//! `cMacroRename`'s index, c-macro-renames.ts:58-89).

use super::c_macro_rename_memo::CMacroRenameMemo;
use ::resolve_base::context::MemoryContext;

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.h", "#define T Real\n");
    ctx.add_file("a.c", "#define U Other\n");
    ctx.add_file("b.c", "int x;\n");
    ctx.add_file("c.h", "#define V W\n");
    ctx
}

#[test]
fn zut_header_rename_counts_for_every_file() {
    let ctx = project();
    let memo = CMacroRenameMemo::default();
    for file in ["a.c", "b.c", "c.h", "elsewhere/z.h"] {
        assert!(memo.may_rename("T", file, &ctx), "{file}");
    }
}

#[test]
fn zut_source_rename_counts_only_in_that_source() {
    let ctx = project();
    let memo = CMacroRenameMemo::default();
    assert!(memo.may_rename("U", "a.c", &ctx));
    assert!(!memo.may_rename("U", "b.c", &ctx));
    assert!(!memo.may_rename("U", "c.h", &ctx));
}

#[test]
fn zut_name_nothing_renames_is_free() {
    let ctx = project();
    let memo = CMacroRenameMemo::default();
    assert!(!memo.may_rename("Real", "a.c", &ctx));
    assert!(!memo.may_rename("Missing", "missing.c", &ctx));
}
