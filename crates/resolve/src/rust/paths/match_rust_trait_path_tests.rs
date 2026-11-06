use super::match_rust_trait_path;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn an_outside_trait_alias_requires_its_impls_argument_type() {
    let source = "use std::io::Write as W;\npub struct Sink;\npub struct Other;\nimpl std::io::Write for Sink {\n fn flush(&self) {}\n}\nfn f(other: Other) {\n W::flush(other);\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let f = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        source,
        "W::flush(other)",
        "W::flush",
        &f.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        match_rust_trait_path("W", "flush", &r, cx),
        RustCallResult::Answer(None)
    ));
}
