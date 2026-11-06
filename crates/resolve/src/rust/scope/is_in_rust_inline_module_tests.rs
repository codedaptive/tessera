use super::is_in_rust_inline_module::is_in_rust_inline_module;
use crate::resolve::context::ResolutionContext;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::sample_rust_project;

#[test]
fn an_item_in_the_inline_module_of_the_name() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let deep = ctx.get_nodes_by_name("deep").remove(0);
    let take = ctx.get_nodes_by_name("take").remove(0);
    assert!(is_in_rust_inline_module(&deep, "inner", cx));
    assert!(!is_in_rust_inline_module(&deep, "outer", cx));
    assert!(!is_in_rust_inline_module(&take, "inner", cx));
}
