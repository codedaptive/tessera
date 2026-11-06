//! Sibling unit tests of `match_rust_type_path_method`: a multi-segment module path (`crate::util::Thing::make`) names exactly
//! the walked type's impl method. A std head, a lowercase type segment, or a method the type does not declare names none.

use super::match_rust_type_path_method::match_rust_type_path_method;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const LIB: &str =
    "pub mod util;\npub fn f() {\n    let _last = 0;\n    crate::util::Thing::make();\n}\n";
const UTIL: &str =
    "pub struct Thing;\nimpl Thing {\n    pub fn make() -> Thing {\n        Thing\n    }\n}\n";

#[test]
fn a_module_path_to_a_type_method_names_that_impl_method() {
    let ctx = rust_project(&[("src/lib.rs", LIB), ("src/util.rs", UTIL)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let make = declared(&ctx, "src/util.rs", "make");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        LIB,
        "crate::util::Thing::make()",
        "crate::util::Thing::make",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let found = match_rust_type_path_method(&r, cx).expect("the type's method");
    assert_eq!(found.target_node_id, make.id);
}

/// Enhanced control (std head): a std path is std's, never a project type's method.
#[test]
fn a_std_path_names_no_project_method() {
    let ctx = rust_project(&[("src/lib.rs", LIB), ("src/util.rs", UTIL)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        LIB,
        "crate::util::Thing::make()",
        "std::util::Thing::make",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(match_rust_type_path_method(&r, cx).is_none());
}

/// Enhanced control (method not declared): `Thing` declares no `missing`, so the path names no method.
#[test]
fn a_method_the_type_does_not_declare_names_no_method() {
    let ctx = rust_project(&[("src/lib.rs", LIB), ("src/util.rs", UTIL)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        LIB,
        "crate::util::Thing::make()",
        "crate::util::Thing::missing",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(match_rust_type_path_method(&r, cx).is_none());
}

/// Enhanced control (type segment): a lowercase middle segment is a module, not a type, so it names no method.
#[test]
fn a_lowercase_type_segment_names_no_method() {
    let ctx = rust_project(&[("src/lib.rs", LIB), ("src/util.rs", UTIL)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        LIB,
        "crate::util::Thing::make()",
        "crate::util::thing::make",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(match_rust_type_path_method(&r, cx).is_none());
}
