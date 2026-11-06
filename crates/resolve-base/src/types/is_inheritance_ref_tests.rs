//! Only `extends` and `implements` references are inheritance references.

use super::is_inheritance_ref;
use crate::resolve::test_support::uref;
use crate::shared::{EdgeKind, Language, ReferenceKind};

fn of_kind(kind: ReferenceKind) -> bool {
    is_inheritance_ref(&uref("a", "B", kind, "a.ts", Language::Typescript, 1))
}

#[test]
fn extends_and_implements_are_inheritance() {
    assert!(of_kind(EdgeKind::Extends.into()));
    assert!(of_kind(EdgeKind::Implements.into()));
}

#[test]
fn other_kinds_are_not() {
    assert!(!of_kind(EdgeKind::Calls.into()));
    assert!(!of_kind(EdgeKind::Imports.into()));
    assert!(!of_kind(ReferenceKind::FunctionRef));
}
