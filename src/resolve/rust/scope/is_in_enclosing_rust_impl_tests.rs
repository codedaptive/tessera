use super::is_in_enclosing_rust_impl::is_in_enclosing_rust_impl;
use crate::resolve::context::MemoryContext;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::{node, uref};
use crate::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn an_item_of_the_impl_above_the_reference() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "type Err = u8;\nimpl FromStr for V {\n    type Err = E;\n    fn f() -> Self::Err {}\n}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let r = uref("f", "Err", ReferenceKind::Edge(EdgeKind::References), "a.rs", Language::Rust, 4);
    let inner = node("i", NodeKind::TypeAlias, "Err", "V::Err", "a.rs", Language::Rust, 3);
    let outer = node("o", NodeKind::TypeAlias, "Err", "Err", "a.rs", Language::Rust, 1);
    assert!(is_in_enclosing_rust_impl(&inner, &r, cx));
    assert!(!is_in_enclosing_rust_impl(&outer, &r, cx));
}
