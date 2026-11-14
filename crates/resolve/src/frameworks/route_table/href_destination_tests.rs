use super::{test_support::route, HrefDestination};
use crate::frameworks::href::HrefLiteral;

// Fork frameworks/nextjs.ts:175-179: a destination is the route node and the arm that named it.
#[test]
fn zut_clone_keeps_node_and_arm() {
    let arm = HrefLiteral { path: "/a".into(), display: "/a?x=1".into(), alternates: Vec::new() };
    let destination = HrefDestination { node: route("a"), href: arm.clone() };
    let copy = destination.clone();
    assert_eq!(copy.node.id, "a");
    assert_eq!(copy.href, arm);
}
