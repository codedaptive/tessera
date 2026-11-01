//! A call on a receiver its declaration types.

use super::typed_receiver_call::typed_receiver_call;
use crate::resolve::context::{MemoryContext, ResolutionContext};
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::test_support::{swift_project, uref};
use crate::resolve::types::ResolvedBy;
use crate::shared::{EdgeKind, Language};

const DEFS: &str = "final class Store {
    func contains(_ id: Int) -> Bool { false }
}
final class Bag {
    func contains(_ id: Int) -> Bool { true }
}
class Motor {
    func start() {}
}
";

const USE: &str = "final class Screen {
    var store: Store!
    var count: Int = 0
    func a(_ b: Bag) -> Bool { b.contains(1) }
    func c() -> Bool { store.contains(1) }
    func d() { let x = JSONDecoder(); x.decode() }
    func e(_ b: Bag) { b.missing() }
    func f<E: Motor, F>(_ e: E, _ f: F) { e.start(); f.go() }
    func g() { unknown.contains(1) }
}
";

fn project() -> MemoryContext {
    swift_project(&[
        ("Sources/App/Defs.swift", DEFS),
        ("Sources/App/Use.swift", USE),
    ])
}

fn typed(ctx: &MemoryContext, receiver: &str, method: &str, line: u32) -> Option<Option<String>> {
    let r = uref(
        "c",
        &format!("{receiver}.{method}"),
        EdgeKind::Calls.into(),
        "Sources/App/Use.swift",
        Language::Swift,
        line,
    );
    typed_receiver_call(receiver, method, &r, ctx, &SwiftMemo::default()).map(|answer| {
        answer.map(|m| {
            assert_eq!(
                (m.confidence, m.resolved_by),
                (0.9, ResolvedBy::InstanceMethod)
            );
            ctx.get_node_by_id(&m.target_node_id)
                .expect("node")
                .qualified_name
        })
    })
}

#[test]
fn a_parameter_or_a_property_types_the_call() {
    let ctx = project();
    assert_eq!(
        typed(&ctx, "b", "contains", 4),
        Some(Some("Bag::contains".into()))
    );
    assert_eq!(
        typed(&ctx, "store", "contains", 5),
        Some(Some("Store::contains".into()))
    );
}

#[test]
fn an_outside_type_or_a_built_in_member_or_an_unbounded_parameter_is_no_edge() {
    let ctx = project();
    assert_eq!(typed(&ctx, "x", "decode", 6), Some(None));
    assert_eq!(typed(&ctx, "f", "go", 8), Some(None));
}

#[test]
fn a_bounded_parameter_reads_its_bound() {
    let ctx = project();
    assert_eq!(
        typed(&ctx, "e", "start", 8),
        Some(Some("Motor::start".into()))
    );
}

#[test]
fn a_project_type_without_the_method_or_an_untyped_receiver_leaves_it_open() {
    let ctx = project();
    assert_eq!(typed(&ctx, "b", "missing", 7), None);
    assert_eq!(typed(&ctx, "unknown", "contains", 9), None);
}
