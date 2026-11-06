//! Sibling unit tests of `rust_path_return`: a path call's value is the return type its function signature writes: a free
//! function in the file, or an associated function of a type (a constructor returns its type). A `?` on a constructor
//! that returns no `Option` or `Result` has no value, and a path the project does not declare has none.

use super::rust_path_return::rust_path_return;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing;\nimpl Thing {\n    pub fn new() -> Thing {\n        Thing\n    }\n    pub fn fresh() -> Inner {\n        Inner\n    }\n}\npub fn make() -> Inner {\n    Inner\n}\npub fn lone() -> Option<Inner> {\n    None\n}\nfn f() {\n    let _last = 0;\n}\n";

/// The value of the path call `callee` with `unwraps` `?`s, at the body's `let _last`.
fn value_of(callee: &str, unwraps: usize) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let at = SRC.find("let _last").expect("the body is written");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _last",
        callee,
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    rust_path_return(callee, at, unwraps, &r, cx).map(|w| w.text)
}

#[test]
fn a_free_function_returns_its_signature_type() {
    assert_eq!(value_of("make", 0).as_deref(), Some("Inner"));
}

#[test]
fn an_associated_function_returns_its_signature_type() {
    assert_eq!(value_of("Thing::fresh", 0).as_deref(), Some("Inner"));
}

#[test]
fn a_constructor_returns_its_type() {
    assert_eq!(value_of("Thing::new", 0).as_deref(), Some("Thing"));
}

/// Enhanced control (constructor unwrap): `Thing::new` returns `Thing`, not an `Option` or `Result`, so a `?` on it has no
/// value.
#[test]
fn a_try_on_a_constructor_that_returns_no_option_has_no_value() {
    assert_eq!(value_of("Thing::new", 1), None);
}

#[test]
fn a_try_on_a_free_function_returning_an_option_gives_its_payload() {
    assert_eq!(value_of("lone", 1).as_deref(), Some("Inner"));
}

#[test]
fn a_path_the_project_does_not_declare_has_no_value() {
    assert_eq!(value_of("nothing", 0), None);
}
