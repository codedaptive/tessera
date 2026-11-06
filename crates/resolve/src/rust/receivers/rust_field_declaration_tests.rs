use super::rust_field_declaration;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::{rust_project, source_ref};
use crate::shared::{EdgeKind, ReferenceKind};

#[test]
fn macro_fields_keep_their_own_pin_metadata() {
    let source = "pin_project! {\n pub struct Timeout<W> {\n #[pin]\n inner:W,\n timer: Option<Sleep>,\n }\n}\nfn run() { here(); }\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        source,
        "here()",
        "here",
        "run",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(
        rust_field_declaration("Timeout", "inner", &r, cx),
        Some(("W".into(), true))
    );
    assert_eq!(
        rust_field_declaration("Timeout", "timer", &r, cx),
        Some(("Option<Sleep>".into(), false))
    );
    assert!(rust_field_declaration("Timeout", "missing", &r, cx).is_none());
}
