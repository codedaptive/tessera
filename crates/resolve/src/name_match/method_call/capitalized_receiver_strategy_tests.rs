//! A call on an instance named after its class.

use super::capitalized_receiver_strategy::capitalized_receiver_strategy;
use ::resolve_base::context::ResolutionContext;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
fn a_receiver_whose_capitalized_name_is_a_class() {
    let ctx = swift_project(&[(
        "Sources/A/Store.swift",
        "final class Store {\n    func contains(_ id: Int) -> Bool { false }\n}\nfinal class Bag {\n    func contains(_ id: Int) -> Bool { true }\n}\n",
    )]);
    let r = uref(
        "c",
        "store.contains",
        EdgeKind::Calls.into(),
        "Sources/A/Use.swift",
        Language::Swift,
        1,
    );
    let m = capitalized_receiver_strategy("store", "contains", &r, &ctx).expect("resolved");
    assert_eq!(
        (m.confidence, m.resolved_by, m.by_name),
        (0.8, ResolvedBy::InstanceMethod, true)
    );
    assert_eq!(
        ctx.get_node_by_id(&m.target_node_id)
            .unwrap()
            .qualified_name,
        "Store::contains"
    );
    assert!(capitalized_receiver_strategy("Store", "contains", &r, &ctx).is_none());
    assert!(capitalized_receiver_strategy("tape", "contains", &r, &ctx).is_none());
    assert!(capitalized_receiver_strategy("", "contains", &r, &ctx).is_none());
}
