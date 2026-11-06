//! A by-name guess landing on the caller through another object.

use super::is_foreign_receiver_self_loop::is_foreign_receiver_self_loop;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn another_objects_call_to_the_callers_name_is_no_recursion() {
    let m = node(
        "unbind",
        NodeKind::Method,
        "unbind",
        "W::unbind",
        "A.swift",
        Language::Swift,
        1,
    );
    let r = uref(
        "unbind",
        "wrapped.unbind",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        2,
    );
    assert!(is_foreign_receiver_self_loop(&m, "wrapped", &r));
    assert!(!is_foreign_receiver_self_loop(&m, "self", &r));
    let other = uref(
        "other",
        "wrapped.unbind",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        2,
    );
    assert!(!is_foreign_receiver_self_loop(&m, "wrapped", &other));
    let go = uref(
        "unbind",
        "w.unbind",
        EdgeKind::Calls.into(),
        "a.go",
        Language::Go,
        2,
    );
    assert!(!is_foreign_receiver_self_loop(&m, "w", &go));
}
