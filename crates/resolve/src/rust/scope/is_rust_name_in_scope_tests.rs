use super::is_rust_name_in_scope::is_rust_name_in_scope;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
const READS: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);

#[test]
fn a_bare_call_reaches_what_a_use_binds_and_the_files_own_items() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(is_rust_name_in_scope(&p.named("src/util.rs", "take"), &p.at("take", CALLS, 7, 4), cx));
    assert!(is_rust_name_in_scope(&p.named("src/caller.rs", "local"), &p.at("local", CALLS, 10, 4), cx));
}

#[test]
fn a_private_item_is_out_of_scope_outside_its_module() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let private = p.named("src/util.rs", "private_helper");
    assert!(!is_rust_name_in_scope(&private, &p.at("private_helper", CALLS, 9, 4), cx));
}

/// Fork-wrong (R-5), the fork's answer: a renamed `use` (`other as renamed`) leaves `other` in scope.
#[test]
fn fork_a_renamed_uses_original_name_stays_in_scope() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(is_rust_name_in_scope(&p.named("src/util.rs", "other"), &p.at("other", CALLS, 8, 4), cx));
}

/// Correct: only the alias is bound, so a bare `other()` names nothing the caller brings in.
#[test]
#[ignore = "fork-wrong (R-5): the fork binds a renamed use's original name too"]
fn correct_a_renamed_uses_original_name_is_out_of_scope() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(!is_rust_name_in_scope(&p.named("src/util.rs", "other"), &p.at("other", CALLS, 8, 4), cx));
}

#[test]
fn a_variant_is_called_only_through_a_use_of_it_and_never_read_as_a_type() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let fast = p.named("src/models.rs", "Fast");
    assert!(is_rust_name_in_scope(&fast, &p.at("Fast", CALLS, 13, 12), cx));
    assert!(!is_rust_name_in_scope(&fast, &p.at("Fast", READS, 13, 12), cx));
    assert!(!is_rust_name_in_scope(&p.named("src/models.rs", "Slow"), &p.at("Slow", CALLS, 15, 12), cx));
}

#[test]
fn a_name_through_a_path_is_what_the_path_names() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let r = p.at("other", CALLS, 14, 25);
    assert!(is_rust_name_in_scope(&p.named("src/util.rs", "other"), &r, cx));
    assert!(!is_rust_name_in_scope(&p.named("src/models.rs", "other"), &r, cx));
}
