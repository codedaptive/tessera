//! Component attributes as supertype references, through the shared walker (zone integration tests).

use super::test_support::{refs, run};
use ::shared::{EdgeKind, NodeKind};

#[test]
fn zit_extends_and_implements_attributes_are_references_from_the_component() {
    let result = run("H.cfc", "component output=false EXTENDS=\"app.Base\"\n implements=\" IFoo , ,IBar\" {\n function run() {}\n}\n");
    assert_eq!(refs(&result, EdgeKind::Extends), vec![("app.Base", 1)]);
    assert_eq!(refs(&result, EdgeKind::Implements), vec![("IFoo", 2), ("IBar", 2)]);
    let class = result.nodes.iter().find(|n| n.kind == NodeKind::Class).unwrap();
    let from_class = result.unresolved_references.iter().filter(|r| r.from_node_id == class.id).count();
    assert_eq!(from_class, 3);
}

#[test]
fn zit_a_component_without_supertype_attributes_has_none() {
    let result = run("H.cfc", "component accessors=\"true\" {\n}\n");
    assert!(refs(&result, EdgeKind::Extends).is_empty() && refs(&result, EdgeKind::Implements).is_empty());
}
