use super::rust_ref_offset::rust_ref_offset;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::{sample_rust_project, uref};
use crate::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn a_references_line_start_plus_its_column() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut r = uref(
        "f",
        "take",
        ReferenceKind::Edge(EdgeKind::Calls),
        "src/caller.rs",
        Language::Rust,
        2,
    );
    r.column = 4;
    assert_eq!(rust_ref_offset(&r, cx), 27);
}

#[test]
fn a_references_utf16_column_is_converted_before_scope_lookup() {
    let mut ctx = crate::resolve::context::MemoryContext::default();
    ctx.add_file("a.rs", "\"🦀Я\" take();\n");
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut r = uref(
        "f",
        "take",
        ReferenceKind::Edge(EdgeKind::Calls),
        "a.rs",
        Language::Rust,
        1,
    );
    r.column = 6;
    assert_eq!(rust_ref_offset(&r, cx), 9);
}
