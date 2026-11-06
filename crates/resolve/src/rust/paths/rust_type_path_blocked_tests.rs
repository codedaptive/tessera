use super::rust_type_path_blocked;
use crate::resolve::{
    rust::{RustCx, RustMemo},
    test_support::{rust_project, source_ref},
};
use crate::shared::{EdgeKind, ReferenceKind};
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
