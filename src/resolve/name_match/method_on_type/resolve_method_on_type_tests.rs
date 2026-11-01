//! A method looked up on a type, then on what the type conforms to.

use super::resolve_method_on_type::resolve_method_on_type;
use crate::resolve::context::MemoryContext;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::test_support::{node, swift_project, uref};
use crate::resolve::types::{ResolvedBy, UnresolvedRef};
use crate::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn call(file: &str, kind: ReferenceKind) -> UnresolvedRef {
    uref("caller", "x.parse", kind, file, Language::Swift, 3)
}

fn target(ctx: &MemoryContext, type_name: &str, method: &str, r: &UnresolvedRef) -> Option<String> {
    let memo = SwiftMemo::default();
    resolve_method_on_type(
        type_name,
        method,
        r,
        ctx,
        &memo,
        0.9,
        ResolvedBy::InstanceMethod,
    )
    .map(|m| ctx_qn(ctx, &m.target_node_id))
}

fn ctx_qn(ctx: &MemoryContext, id: &str) -> String {
    use crate::resolve::context::ResolutionContext;
    let n = ctx.get_node_by_id(id).expect("target node");
    format!("{}@{}", n.qualified_name, n.file_path)
}

#[test]
fn the_types_own_method_not_a_namesakes() {
    let ctx = swift_project(&[(
        "Sources/A/P.swift",
        "final class Parser {\n    func parse() -> Int { 0 }\n}\nfinal class Lexer {\n    func parse() -> Int { 1 }\n}\n",
    )]);
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Parser", "parse", &r).as_deref(),
        Some("Parser::parse@Sources/A/P.swift")
    );
    assert_eq!(target(&ctx, "Tape", "parse", &r), None);
}

#[test]
fn the_answer_carries_the_confidence_and_strategy_asked_for() {
    let ctx = swift_project(&[(
        "Sources/A/P.swift",
        "struct Parser {\n    func parse() {}\n}\n",
    )]);
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    let memo = SwiftMemo::default();
    let found = resolve_method_on_type(
        "Parser",
        "parse",
        &r,
        &ctx,
        &memo,
        0.85,
        ResolvedBy::InstanceMethod,
    )
    .expect("resolved");
    assert_eq!(found.confidence, 0.85);
    assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
}

#[test]
fn of_two_same_named_owners_the_call_sites_file_first() {
    let mut a = node(
        "a",
        NodeKind::Method,
        "log",
        "Logger::log",
        "a/L.swift",
        Language::Swift,
        2,
    );
    a.end_line = 2;
    let mut b = node(
        "b",
        NodeKind::Method,
        "log",
        "Logger::log",
        "b/L.swift",
        Language::Swift,
        2,
    );
    b.end_line = 2;
    let mut ctx = MemoryContext::default();
    ctx.add_node(a);
    ctx.add_node(b);
    let r = call("b/L.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Logger", "log", &r).as_deref(),
        Some("Logger::log@b/L.swift")
    );
    let r = call("c/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Logger", "log", &r).as_deref(),
        Some("Logger::log@a/L.swift")
    );
}

#[test]
fn a_function_value_takes_only_a_single_match() {
    let a = node(
        "a",
        NodeKind::Method,
        "log",
        "Logger::log",
        "a/L.swift",
        Language::Swift,
        2,
    );
    let b = node(
        "b",
        NodeKind::Method,
        "log",
        "Logger::log",
        "b/L.swift",
        Language::Swift,
        2,
    );
    let mut ctx = MemoryContext::default();
    ctx.add_node(a);
    ctx.add_node(b);
    let r = call("b/L.swift", ReferenceKind::FunctionRef);
    assert_eq!(target(&ctx, "Logger", "log", &r), None);
}

#[test]
fn a_method_an_extended_only_supertype_supplies() {
    let ctx = swift_project(&[
        (
            "App/Card.swift",
            "import SwiftUI\nextension View {\n    func cardStyle() -> some View { padding() }\n}\n",
        ),
        (
            "App/Home.swift",
            "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"a\") }\n}\n",
        ),
    ]);
    let r = call("App/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "HomeView", "cardStyle", &r).as_deref(),
        Some("View::cardStyle@App/Card.swift")
    );
}

#[test]
fn a_method_a_declared_supertype_supplies_and_a_cycle_ends() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {\n    func run() {}\n}\nclass Mid: Base {}\nclass Leaf: Mid {}\nprotocol P: Q {}\nprotocol Q: P {}\n",
    )]);
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Leaf", "run", &r).as_deref(),
        Some("Base::run@Sources/A/T.swift")
    );
    assert_eq!(target(&ctx, "P", "run", &r), None);
}

#[test]
fn a_method_of_another_language_family_is_not_the_types() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node(
        "k",
        NodeKind::Method,
        "parse",
        "Parser::parse",
        "a/P.kt",
        Language::Kotlin,
        2,
    ));
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    assert_eq!(target(&ctx, "Parser", "parse", &r), None);
}
