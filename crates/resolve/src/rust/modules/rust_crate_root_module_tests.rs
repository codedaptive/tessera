use super::rust_crate_root_module::rust_crate_root_module;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for path in ["src/lib.rs", "src/main.rs", "src/a.rs", "tests/t.rs", "tests/support/mod.rs", "src/bin/tool/main.rs", "src/bin/tool/x.rs"] {
        ctx.add_disk_file(path, "");
    }
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx
}

#[test]
fn a_source_file_is_under_the_library_root_with_main_beside_it() {
    let ctx = project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_crate_root_module("src/a.rs", cx).expect("root");
    assert_eq!((m.file.as_str(), m.dir.as_str(), m.alt.as_deref()), ("src/lib.rs", "src", Some("src/main.rs")));
    let m = rust_crate_root_module("src/main.rs", cx).expect("root");
    assert_eq!((m.file.as_str(), m.alt.as_deref()), ("src/main.rs", Some("src/lib.rs")));
}

#[test]
fn a_target_is_its_own_root_and_a_shared_test_module_has_none() {
    let ctx = project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let file = |p| rust_crate_root_module(p, cx).map(|m| m.file);
    assert_eq!(file("tests/t.rs").as_deref(), Some("tests/t.rs"));
    assert_eq!(file("src/bin/tool/x.rs").as_deref(), Some("src/bin/tool/main.rs"));
    assert_eq!(file("tests/support/mod.rs"), None);
}
