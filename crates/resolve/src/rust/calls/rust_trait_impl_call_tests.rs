use super::{rust_methods_named, rust_trait_impl_call};
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn a_single_trait_impl_is_selected_at_the_typed_confidence() {
    let src = "pub trait Read { fn get(&self); }\npub struct Value;\nimpl Read for Value {\n fn get(&self) {}\n}\nfn f() { here(); }\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let f = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        src,
        "here()",
        "get",
        &f.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let own = rust_methods_named("Value", "get", cx);
    let found = rust_trait_impl_call(own.clone(), "", &[], &r, cx).unwrap();
    assert_eq!(found.target_node_id, own[0].id);
    assert_eq!(found.confidence, 0.9);
}

#[test]
fn zit_outside_trait_wins_over_project_trait_not_in_scope() {
    let owner = "pub struct S;\nimpl External for S {\n fn m(&self) {}\n}\nimpl crate::traits::Project for S {\n fn m(&self) {}\n}\n";
    let caller = "fn f(s: crate::owner::S) { s.m(); }\n";
    let ctx = rust_project(&[("src/owner.rs", owner), ("src/traits.rs", "pub trait Project { fn m(&self); }\n"), ("src/caller.rs", caller)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let from = declared(&ctx, "src/caller.rs", "f");
    let r = source_ref(caller, "s.m()", "m", &from.id, "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
    let own = rust_methods_named("S", "m", cx);
    let found = rust_trait_impl_call(own, "", &["src/owner.rs".into()], &r, cx);
    assert!(found.is_some(), "outside trait method must be callable");
    let found = found.unwrap();
    use ::resolve_base::context::ResolutionContext;
    let target = ctx.get_nodes_in_file("src/owner.rs").into_iter().find(|n| n.name == "m" && n.start_line == 3).unwrap();
    assert_eq!(found.target_node_id, target.id);
    assert_eq!(found.confidence, 0.9);
}
