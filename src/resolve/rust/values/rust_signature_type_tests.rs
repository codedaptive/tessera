//! Sibling unit tests of `rust_signature_type`: a function's return type is the text its signature writes after `->`. A
//! function that returns nothing has no return type, and a node with no signature has none either.

use super::rust_signature_type::rust_signature_type;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::{declared, node, rust_project};
use crate::shared::{Language, NodeKind};

const SRC: &str = "pub struct Inner;\npub fn make() -> Inner {\n    Inner\n}\npub fn run(x: u8) {\n    let _y = x;\n}\n";

#[test]
fn a_function_returns_the_type_its_signature_writes() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let written =
        rust_signature_type(&declared(&ctx, "src/lib.rs", "make"), cx).expect("the return type");
    assert_eq!(written.text, "Inner");
    assert_eq!(written.file, "src/lib.rs");
}

#[test]
fn a_function_with_no_return_type_has_none() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_signature_type(&declared(&ctx, "src/lib.rs", "run"), cx).is_none());
}

#[test]
fn a_node_with_no_signature_has_no_return_type() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let bare = node(
        "bare",
        NodeKind::Function,
        "bare",
        "bare",
        "src/lib.rs",
        Language::Rust,
        2,
    );
    assert!(rust_signature_type(&bare, cx).is_none());
}
