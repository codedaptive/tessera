//! Integration tests for the callable-trait distinction between outside and project traits.

use super::is_rust_trait_callable;
use crate::rust::{RustCx, RustMemo};
use crate::test_support::rust_project;
use ::resolve_base::test_support::{declared, source_ref};
use ::shared::{EdgeKind, ReferenceKind};

fn callable(name: &str, caller: &str) -> bool {
    let owner = "pub struct S;\nimpl External for S {\n fn m(&self) {}\n}\n";
    let ctx = rust_project(&[
        ("src/owner.rs", owner),
        ("src/traits.rs", "pub trait Project { fn m(&self); }\n"),
        ("src/caller.rs", caller),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let sample = declared(&ctx, "src/owner.rs", "m");
    let from = declared(&ctx, "src/caller.rs", "f");
    let r = source_ref(caller, "s.m()", "m", &from.id, "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
    is_rust_trait_callable(name, &r, &sample, cx)
}

#[test]
fn zit_outside_trait_is_callable_without_import() {
    assert!(callable("External", "fn f(s: S) { s.m(); }\n"));
}

#[test]
fn zit_project_trait_not_in_scope_is_not_callable() {
    assert!(!callable("Project", "fn f(s: S) { s.m(); }\n"));
}

#[test]
fn zit_imported_project_trait_is_callable() {
    assert!(callable("Project", "use crate::traits::Project;\nfn f(s: S) { s.m(); }\n"));
}
