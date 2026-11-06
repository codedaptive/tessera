use super::rust_pathed_in_scope::rust_pathed_in_scope;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::RustCaller;
use crate::shared::{EdgeKind, ReferenceKind};

#[test]
fn a_crate_path_names_the_item_of_the_module_it_walks_to() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let r = p.at("other", ReferenceKind::Edge(EdgeKind::Calls), 14, 25);
    let line = "    let y = crate::util::other();";
    let prefix = vec!["crate".to_string()];
    assert!(rust_pathed_in_scope(&p.named("src/util.rs", "other"), &r, cx, (&prefix, "util"), line));
    assert!(!rust_pathed_in_scope(&p.named("src/models.rs", "other"), &r, cx, (&prefix, "util"), line));
}
