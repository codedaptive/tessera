//! Sibling unit tests of `rust_receiver_text`: the receiver text of a call is the source text before the referenced method,
//! read at the reference's own position. A chain whose root is an untyped lowercase name has no receiver text, and so does a
//! chain whose method is not the referenced one.

use super::rust_receiver_text::rust_receiver_text;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Sink;\npub struct Holder {\n    pub inner: Sink,\n}\nimpl Holder {\n    pub fn run(&self) {\n        self.inner.get();\n        self.inner.other();\n    }\n}\nfn f(x: Sink) {\n    x.get();\n}\n";

#[test]
fn a_chain_receiver_is_the_text_before_the_referenced_method() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let run = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        SRC,
        "self.inner.get()",
        "get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(rust_receiver_text(&r, cx).as_deref(), Some("self.inner"));
}

/// Enhanced control (untyped root): `x` is a lowercase name whose type the chain does not write, so there is no receiver.
#[test]
fn an_untyped_lowercase_root_has_no_receiver_text() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let f = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "x.get()",
        "get",
        &f.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(rust_receiver_text(&r, cx), None);
}

/// Enhanced control (other method): the chain's method is `other`, not the referenced `get`, so no receiver text is read.
#[test]
fn a_chain_whose_method_is_not_the_referenced_one_has_no_receiver_text() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let run = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        SRC,
        "self.inner.other()",
        "get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(rust_receiver_text(&r, cx), None);
}
