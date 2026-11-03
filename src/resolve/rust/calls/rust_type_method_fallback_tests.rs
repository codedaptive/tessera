use super::rust_type_method_fallback;
use crate::resolve::{
    rust::{RustCx, RustMemo},
    test_support::{rust_project, source_ref},
};
use crate::shared::{EdgeKind, ReferenceKind};
#[test]
fn an_inherent_alias_impl_precedes_the_provided_method_stage() {
    let src = "pub struct Value;\npub type Alias = Value;\nimpl Alias {\n pub fn get(&self) {}\n}\nfn f() { here(); }";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        src,
        "here()",
        "get",
        "f",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let found = rust_type_method_fallback("Value", &[], "get", &r, cx, 0)
        .flatten()
        .unwrap();
    assert_eq!(found.confidence, 0.85);
    assert!(
        rust_type_method_fallback("Value", &[], "missing", &r, cx, 0)
            .flatten()
            .is_none()
    );
}
