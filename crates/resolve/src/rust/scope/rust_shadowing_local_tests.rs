use super::rust_shadowing_local::rust_shadowing_local;
use crate::rust::modules::rust_ref_offset;
use crate::rust::scopes::RustBindingKind;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
fn a_parameter_shadows_but_a_name_no_local_binds_does_not() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let shadow = p.at("shadow", CALLS, 12, 4);
    let local = rust_shadowing_local("shadow", &shadow, rust_ref_offset(&shadow, cx), None, cx);
    assert_eq!(local.map(|b| b.kind), Some(RustBindingKind::Param));
    let take = p.at("take", CALLS, 7, 4);
    assert_eq!(rust_shadowing_local("take", &take, rust_ref_offset(&take, cx), None, cx), None);
}
