//! A Swift member call resolved through its receiver, strategy by strategy.

use super::match_method_call::match_method_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::swift::type_visibility::SwiftMemo;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const DEFS: &str = "final class Store {
    func contains(_ id: Int) -> Bool { false }
}
final class Bag {
    func contains(_ id: Int) -> Bool { true }
    func shake() {}
}
";

const USE: &str = "final class Screen {
    func a(_ b: Bag) -> Bool { b.contains(1) }
    func b() -> Bool { Store.contains(1) }
    func c() -> Bool { store.contains(1) }
    func d() -> Int { JSONDecoder.decode(1) }
    func e() -> Bool { thing.shake() }
    func f(_ s: Store) { s.shake() }
}
";

fn reached(name: &str, line: u32) -> Option<(String, f64)> {
    let ctx: MemoryContext = swift_project(&[
        ("Sources/App/Defs.swift", DEFS),
        ("Sources/App/Use.swift", USE),
    ]);
    let r = uref(
        "c",
        name,
        EdgeKind::Calls.into(),
        "Sources/App/Use.swift",
        Language::Swift,
        line,
    );
    let m = match_method_call(&r, &ctx, &SwiftMemo::default(), None)?;
    Some((
        ctx.get_node_by_id(&m.target_node_id)?.qualified_name,
        m.confidence,
    ))
}

#[test]
fn a_typed_receiver_then_a_class_then_a_capitalized_receiver() {
    assert_eq!(
        reached("b.contains", 2),
        Some(("Bag::contains".into(), 0.9))
    );
    assert_eq!(
        reached("Store.contains", 3),
        Some(("Store::contains".into(), 0.85))
    );
    assert_eq!(
        reached("store.contains", 4),
        Some(("Store::contains".into(), 0.8))
    );
}

#[test]
fn an_outside_type_receiver_stops_and_a_lone_method_is_guessed() {
    assert_eq!(reached("JSONDecoder.decode", 5), None);
    assert_eq!(reached("thing.shake", 6), Some(("Bag::shake".into(), 0.7)));
}

/// Fork wrong (R-5): `s: Store` types the receiver, Store has no `shake`, and the fork goes on to guess by name
/// (only an undeclared type stops it), so `s.shake()` reaches `Bag::shake`. This port matches the fork.
#[test]
fn fork_a_typed_receiver_whose_type_lacks_the_method_falls_to_the_guesses() {
    assert_eq!(reached("s.shake", 7), Some(("Bag::shake".into(), 0.7)));
}

#[test]
#[ignore = "fork wrong: a receiver typed as a project type that lacks the method is that type's call, never another type's method by name"]
fn correct_a_typed_receiver_whose_type_lacks_the_method_reaches_nothing() {
    assert_eq!(reached("s.shake", 7), None);
}

#[test]
fn a_name_that_is_no_member_call() {
    assert_eq!(reached("contains", 2), None);
    assert_eq!(reached("Store().contains", 3), None);
}
