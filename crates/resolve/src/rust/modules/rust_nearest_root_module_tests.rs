use super::rust_nearest_root_module::rust_nearest_root_module;
use crate::resolve::context::MemoryContext;
use crate::resolve::rust::{RustCx, RustMemo};

#[test]
fn the_first_lib_or_main_up_the_directories() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("kit/main.rs", "");
    ctx.add_disk_file("kit/src/lib.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let file = |p| rust_nearest_root_module(p, cx).map(|m| m.file);
    assert_eq!(file("kit/src/a/b.rs").as_deref(), Some("kit/src/lib.rs"));
    assert_eq!(file("kit/tools/x.rs").as_deref(), Some("kit/main.rs"));
    assert_eq!(file("other/x.rs"), None);
}
