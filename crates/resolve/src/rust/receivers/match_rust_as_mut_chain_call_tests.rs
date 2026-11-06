//! Sibling unit tests of `match_rust_as_mut_chain_call`: a lending pointer's `.as_mut()` or `.as_ref()` lends its pointee's
//! method. A `Box` lends (the working control). A `NonNull` declared `NonNull<T>` lends `T` as well (the fork's
//! `self.entry.as_ref().deadline()`), while a bare `p.deadline()` on a `NonNull` is no lending at all, since `NonNull` is
//! not `Deref`. The `NonNull` lending case checks that the lending rule reaches `Sleep::deadline`.

use super::match_rust_as_mut_chain_call::match_rust_as_mut_chain_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "use std::ptr::NonNull;\npub struct Sleep;\nimpl Sleep {\n    pub fn deadline(&self) -> u64 {\n        0\n    }\n}\nfn lend(p: NonNull<Sleep>, b: Box<Sleep>) {\n    let _last = 0;\n    p.as_mut().deadline();\n    b.as_mut().deadline();\n    p.deadline();\n}\n";

fn target_of(result: RustCallResult) -> Option<String> {
    match result {
        RustCallResult::Answer(Some(found)) => Some(found.target_node_id),
        _ => None,
    }
}

#[test]
fn a_box_lends_its_pointees_method_through_as_mut() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let deadline = declared(&ctx, "src/lib.rs", "deadline");
    let from = declared(&ctx, "src/lib.rs", "lend");
    let r = source_ref(
        SRC,
        "b.as_mut().deadline()",
        "deadline",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(
        target_of(match_rust_as_mut_chain_call(&r, cx)),
        Some(deadline.id)
    );
}

/// Enhanced contract (NonNull lending): `p.as_mut()` on a `NonNull<Sleep>` lends `Sleep`, so `.deadline()` is `Sleep`'s.
#[test]
fn a_nonnull_lends_its_pointees_method_through_as_mut() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let deadline = declared(&ctx, "src/lib.rs", "deadline");
    let from = declared(&ctx, "src/lib.rs", "lend");
    let r = source_ref(
        SRC,
        "p.as_mut().deadline()",
        "deadline",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(
        target_of(match_rust_as_mut_chain_call(&r, cx)),
        Some(deadline.id)
    );
}

/// Enhanced control (bare NonNull): with no `as_mut` or `as_ref` in the chain there is no lending, and `NonNull` is no
/// `Deref`, so the call is not this rule's at all.
#[test]
fn a_bare_nonnull_receiver_is_no_lending() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "lend");
    let r = source_ref(
        SRC,
        "p.deadline()",
        "deadline",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        match_rust_as_mut_chain_call(&r, cx),
        RustCallResult::NotApplicable
    ));
}
