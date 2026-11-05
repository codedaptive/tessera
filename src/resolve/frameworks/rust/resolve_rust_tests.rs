use super::resolve_rust::resolve_rust;
use crate::resolve::{context::MemoryContext, rust::{RustCx, RustMemo}, test_support::{node, uref}, types::ResolvedBy};
use crate::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn handler_service_and_pascalcase_branches_keep_their_scores_and_kinds() {
    let mut ctx = MemoryContext::default();
    for (name, kind) in [("handle_x", NodeKind::Function), ("UserService", NodeKind::Trait), ("User", NodeKind::Struct), ("User2", NodeKind::Struct)] {
        ctx.add_node(node(name, kind, name, name, "src/lib.rs", Language::Rust, 1));
    }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    for (name, confidence) in [("handle_x", 0.8), ("UserService", 0.8), ("User", 0.7)] {
        let r = uref("caller", name, ReferenceKind::Edge(EdgeKind::References), "src/lib.rs", Language::Rust, 20);
        let found = resolve_rust(&r, cx).unwrap();
        assert_eq!(found.target_node_id, name);
        assert_eq!(found.confidence, confidence);
        assert_eq!(found.resolved_by, ResolvedBy::Framework);
    }
    let r = uref("caller", "User2", ReferenceKind::Edge(EdgeKind::References), "src/lib.rs", Language::Rust, 20);
    assert!(resolve_rust(&r, cx).is_none());
}
