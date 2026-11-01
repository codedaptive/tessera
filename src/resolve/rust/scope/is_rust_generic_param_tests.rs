use super::is_rust_generic_param::is_rust_generic_param;
use crate::resolve::context::MemoryContext;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::uref;
use crate::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn a_name_inside_a_generics_list_but_not_one_outside_it() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a.rs", "impl<'de, E> Visitor<'de> for V<E> {\n    fn visit<W: Write>(w: W) -> Result<E::Value, Pin<File>> {}\n}\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let r = |name: &str| uref("f", name, ReferenceKind::Edge(EdgeKind::References), "a.rs", Language::Rust, 2);
    assert!(is_rust_generic_param("E", &r("E"), cx));
    assert!(is_rust_generic_param("W", &r("W"), cx));
    assert!(!is_rust_generic_param("Visitor", &r("Visitor"), cx));
    assert!(!is_rust_generic_param("value", &r("value"), cx));
}
