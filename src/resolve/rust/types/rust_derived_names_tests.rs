use super::rust_derived_names;
use crate::resolve::{
    rust::{RustCx, RustMemo},
    test_support::{declared, rust_project},
};
#[test]
fn only_attached_attributes_are_read_and_multiple_derives_are_kept() {
    let ctx = rust_project(&[(
        "src/lib.rs",
        "#[derive(A)]\n#[other]\n#[derive(crate::B)]\npub struct First;\npub struct Second;\n",
    )]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert_eq!(
        rust_derived_names(&declared(&ctx, "src/lib.rs", "First"), cx),
        ["A", "B"]
    );
    assert!(rust_derived_names(&declared(&ctx, "src/lib.rs", "Second"), cx).is_empty());
}
