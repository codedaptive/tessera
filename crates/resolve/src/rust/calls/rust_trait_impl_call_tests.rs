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
