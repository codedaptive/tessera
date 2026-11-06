//! Copies of one module under sibling roots: the caller's own copy, when uniquely closest.

use super::closest_copy::closest_copy;
use crate::resolve::test_support::{node, uref};
use crate::shared::{EdgeKind, Language, Node, NodeKind};

fn copy(id: &str, file: &str) -> Node {
    node(
        id,
        NodeKind::Function,
        "init",
        "flymod::init",
        file,
        Language::C,
        1,
    )
}

fn caller(file: &str) -> crate::resolve::types::UnresolvedRef {
    uref("x", "init", EdgeKind::Calls.into(), file, Language::C, 3)
}

#[test]
fn the_uniquely_closest_copy_wins() {
    let (a, b) = (
        copy("a", "rc2/flymod/src/m.c"),
        copy("b", "rcpro2/flymod/src/m.c"),
    );
    let r = caller("rcpro2/flymod/main.c");
    assert_eq!(
        closest_copy(&r, &[&a, &b]).map(|n| n.id.as_str()),
        Some("b")
    );
}

#[test]
fn a_tie_or_a_non_copy_gives_none() {
    let (a, b) = (copy("a", "x/m.c"), copy("b", "y/m.c"));
    assert!(closest_copy(&caller("z/main.c"), &[&a, &b]).is_none());
    let other = copy("o", "x/other.c");
    assert!(closest_copy(&caller("x/main.c"), &[&a, &other]).is_none());
    assert!(closest_copy(&caller("x/main.c"), &[&a]).is_none());
    assert!(closest_copy(&caller("x/main.c"), &[]).is_none());
}
