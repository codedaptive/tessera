use super::rust_file_module::rust_file_module;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_files_module_directory() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_file_module("src/lib.rs", cx);
    assert_eq!((m.dir.as_str(), m.root, m.block), ("src", true, None));
    assert_eq!(rust_file_module("src/sync/mod.rs", cx).dir, "src/sync");
    let m = rust_file_module("src/sync.rs", cx);
    assert_eq!((m.dir.as_str(), m.root), ("src/sync", false));
}
