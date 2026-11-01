use super::rust_enum_variants::rust_enum_variants;
use crate::resolve::context::ResolutionContext;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::sample_rust_project;
use crate::shared::NodeKind;

#[test]
fn the_variant_written_inside_the_enum() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mode = ctx.get_nodes_by_name("Mode").into_iter().find(|n| n.kind == NodeKind::Enum).expect("enum");
    assert_eq!(rust_enum_variants(&mode, "Slow", cx).len(), 1);
    assert!(rust_enum_variants(&mode, "Other", cx).is_empty());
}
