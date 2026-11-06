//! Sibling unit tests of `rust_return_instance`: a method's written return type is what the call yields when it has no
//! generic parameters. `Self` in a trait method's signature is the receiver's type, and `Self` in an inherent method stays
//! `Self`.

use super::rust_return_instance::rust_return_instance;
use crate::resolve::rust::types::{RustTypeKind, RustTypeRead, RustWrittenType};
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::{declared, rust_project, source_ref};
use crate::resolve::types::UnresolvedRef;
use crate::shared::{EdgeKind, ReferenceKind};

const SRC: &str = "pub struct Thing;\npub struct Inner;\npub trait Shape {\n    fn make(&self) -> Self;\n}\nimpl Thing {\n    pub fn fresh(&self) -> Self {\n        Thing\n    }\n}\nfn f(x: Thing) {\n    let _last = 0;\n}\n";

fn written(text: &str) -> RustWrittenType {
    RustWrittenType {
        text: text.into(),
        file: "src/lib.rs".into(),
        at: 0,
        ..Default::default()
    }
}

fn receiver_named(name: &str) -> RustTypeRead {
    RustTypeRead {
        kind: RustTypeKind::Named {
            name: name.into(),
            path: vec![],
            args: String::new(),
        },
        wrappers: vec![],
        by_ref: false,
        written: written(name),
    }
}

fn site() -> UnresolvedRef {
    source_ref(
        SRC,
        "let _last",
        "make",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    )
}

#[test]
fn a_return_without_generics_is_what_the_signature_writes() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/lib.rs", "fresh");
    let out = rust_return_instance(
        written("Inner"),
        &target,
        None,
        &receiver_named("Thing"),
        0,
        &site(),
        cx,
    );
    assert_eq!(out.text, "Inner");
}

/// Enhanced control (trait `Self`): a trait method's `Self` is the receiver's type at the call.
#[test]
fn a_trait_methods_self_return_is_the_receivers_type() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/lib.rs", "make");
    let out = rust_return_instance(
        written("Self"),
        &target,
        None,
        &receiver_named("Thing"),
        0,
        &site(),
        cx,
    );
    assert_eq!(out.text, "Thing");
}

/// Enhanced control (inherent `Self`): an inherent method's `Self` is not a trait's, so it stays `Self`.
#[test]
fn an_inherent_methods_self_return_stays_self() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/lib.rs", "fresh");
    let out = rust_return_instance(
        written("Self"),
        &target,
        None,
        &receiver_named("Thing"),
        0,
        &site(),
        cx,
    );
    assert_eq!(out.text, "Self");
}
