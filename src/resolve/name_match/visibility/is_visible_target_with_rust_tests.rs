use super::is_visible_target_with_rust::is_visible_target_with_rust;
use crate::resolve::rust::RustMemo;
use crate::resolve::test_support::{declared, rust_project, source_ref};
use crate::shared::{EdgeKind, ReferenceKind};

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
        &RustMemo::default()
    ));
}
