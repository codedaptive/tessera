use super::is_visible_target_with_rust::is_visible_target_with_rust;
use crate::driver::go::GoMemo;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn a_typed_mark_does_not_bypass_the_test_suite_gate() {
    let src = "fn f() { here(); }";
    let ctx = rust_project(&[
        ("src/app.rs", src),
        ("tests/check.rs", "pub fn helper() {}"),
    ]);
    let n = declared(&ctx, "tests/check.rs", "helper");
    let r = source_ref(
        src,
        "here()",
        "helper",
        "f",
        "src/app.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(!is_visible_target_with_rust(
        &n,
        &r,
        &ctx,
        &RustMemo::default(),
        &GoMemo::default()
    ));
}
