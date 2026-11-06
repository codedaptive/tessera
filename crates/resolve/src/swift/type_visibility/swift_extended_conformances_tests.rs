use super::swift_extended_conformances::swift_extended_conformances;
use super::swift_memo::SwiftMemo;
use crate::resolve::test_support::{node, node_at, swift_project};
use crate::shared::{Language, NodeKind};

const A: &str = "A.swift";

#[test]
fn only_conformances_to_a_type_the_project_only_extends() {
    let ctx = swift_project(&[(
        A,
        "struct HV: View2, Real, Codable {\n}\nextension View2 {\n}\nprotocol Real {}\n",
    )]);
    let memo = SwiftMemo::default();
    assert_eq!(
        swift_extended_conformances(&node_at(&ctx, A, 1), &ctx, &memo),
        ["View2"]
    );
    let kotlin = node("k", NodeKind::Class, "HV", "HV", A, Language::Kotlin, 1);
    assert!(swift_extended_conformances(&kotlin, &ctx, &memo).is_empty());
}
