use super::rust_path_target::rust_path_target;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
fn a_crate_path_names_the_modules_item_and_is_remembered() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let r = p.at("crate::util::other", CALLS, 14, 12);
    let want = p.named("src/util.rs", "other").id;
    assert_eq!(rust_path_target(&r, cx).map(|n| n.id), Some(want.clone()));
    assert_eq!(rust_path_target(&r, cx).map(|n| n.id), Some(want));
}

#[test]
fn no_module_by_that_name_or_a_path_through_a_type_is_none() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(rust_path_target(&p.at("crate::nowhere::other", CALLS, 14, 12), cx).is_none());
    assert!(rust_path_target(&p.at("Mode::new", CALLS, 14, 12), cx).is_none());
    assert!(rust_path_target(&p.at("take", CALLS, 7, 4), cx).is_none());
}
