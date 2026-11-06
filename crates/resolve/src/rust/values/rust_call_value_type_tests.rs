use super::rust_call_value_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
fn a_pointer_constructor_keeps_its_held_type_and_does_not_accept_a_try() {
    let src = "pub struct Item;\nfn f() { here(); }";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let s = rust_scopes_of("src/lib.rs", cx).unwrap();
    let at = src.find("here()").unwrap();
    let r = source_ref(
        src,
        "here()",
        "new",
        "f",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let made = rust_call_value_type(("Box::new", "Item"), (0, 0), at, &s, &r, cx, 0).unwrap();
    assert_eq!(made.text, "Item");
    assert_eq!(made.wrappers, ["Box"]);
    assert!(rust_call_value_type(("Box::new", "Item"), (1, 0), at, &s, &r, cx, 0).is_none());
}
