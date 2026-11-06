use super::rust_type_path_blocked;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
fn std_imports_and_local_namespace_aliases_are_not_plain_module_paths() {
    let src = "use std::fs;\nfn f() {\n use crate::b as a;\n here();\n}";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        src,
        "here()",
        "open",
        "f",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_type_path_blocked("fs", &r, cx));
    assert!(rust_type_path_blocked("a", &r, cx));
    assert!(!rust_type_path_blocked("other", &r, cx));
}
