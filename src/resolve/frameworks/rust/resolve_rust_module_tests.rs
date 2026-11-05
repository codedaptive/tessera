use super::resolve_rust_module::resolve_rust_module;
use crate::resolve::{context::MemoryContext, rust::{RustCx, RustMemo}, test_support::node};
use crate::shared::{Language, NodeKind};

#[test]
fn existing_empty_file_does_not_hide_a_later_module_node() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("src/net.rs", "");
    ctx.add_disk_file("src/net/mod.rs", "");
    ctx.add_node(node("first", NodeKind::Function, "f", "f", "src/net/mod.rs", Language::Rust, 1));
    ctx.add_node(node("module", NodeKind::Module, "net", "net", "src/net/mod.rs", Language::Rust, 2));
    assert_eq!(resolve_rust_module("net", RustCx { ctx: &ctx, memo: &RustMemo::default() }), Some(("module".into(), false)));
}
