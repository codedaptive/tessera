//! A member's owner name.

use super::owner_name::owner_name;
use crate::resolve::test_support::node;
use crate::shared::{Language, NodeKind};

fn of(qn: &str) -> Option<String> {
    owner_name(&node(
        "m",
        NodeKind::Method,
        "m",
        qn,
        "A.swift",
        Language::Swift,
        1,
    ))
    .map(String::from)
}

#[test]
fn the_last_segment_before_the_member() {
    assert_eq!(of("App.Kit::Store::save").as_deref(), Some("Store"));
    assert_eq!(of("pkg.Store::save").as_deref(), Some("Store"));
    assert_eq!(of("Store::save").as_deref(), Some("Store"));
}

#[test]
fn no_owner() {
    assert_eq!(of("save"), None);
    assert_eq!(of("::save"), None);
}
