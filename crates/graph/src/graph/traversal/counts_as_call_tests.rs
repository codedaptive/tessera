//! `counts_as_call`: references into types and values are not calls unless marked `fnRef`.

use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use serde_json::json;

use super::counts_as_call::counts_as_call;
use crate::graph::test_support::edge;

#[test]
fn counts_as_call_drops_references_into_types_and_values_only() {
    let rows = [
        ("references constant", E::References, false, K::Constant, false),
        ("references variable", E::References, false, K::Variable, false),
        ("references interface", E::References, false, K::Interface, false),
        ("references type alias", E::References, false, K::TypeAlias, false),
        ("references trait", E::References, false, K::Trait, false),
        ("references enum", E::References, false, K::Enum, false),
        ("references class", E::References, false, K::Class, false),
        ("references class as fnRef callback", E::References, true, K::Class, true),
        ("references function", E::References, false, K::Function, true),
        ("references method", E::References, false, K::Method, true),
        ("references property", E::References, false, K::Property, true),
        ("calls class", E::Calls, false, K::Class, true),
        ("instantiates class", E::Instantiates, false, K::Class, true),
        ("imports interface", E::Imports, false, K::Interface, true),
    ];
    for (name, kind, fn_ref, target_kind, expected) in rows {
        let mut e = edge("a", "b", kind, Some(1));
        if fn_ref {
            e.metadata = json!({ "fnRef": true }).as_object().cloned();
        }
        assert_eq!(counts_as_call(&e, target_kind), expected, "{name}");
    }
}
