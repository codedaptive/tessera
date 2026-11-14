//! Dart self-reference and chain-link decisions through `resolve_one`.

use super::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn type_reference(language: Language, from: &str, line: u32) -> Option<String> {
    let file = "types.source";
    let mut ctx = context_of(vec![
        node("node", NodeKind::Class, "Node", "Node", file, language, 1),
        node("other", NodeKind::Class, "Other", "Other", file, language, 4),
    ]);
    ctx.add_file(file, "class Node {\n  Node next;\n}\nclass Other {\n  Node next;\n}\n");
    let mut r = uref(from, "Node", EdgeKind::References.into(), file, language, line);
    r.column = 6;
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id)
}

fn call(language: Language, from: &str, name: &str, line: &str) -> Option<String> {
    let file = "caller.source";
    let mut ctx = context_of(vec![node(
        "method", NodeKind::Method, name, name, "methods.source", language, 1,
    )]);
    ctx.add_file(file, line);
    let mut r = uref(from, name, EdgeKind::Calls.into(), file, language, 1);
    let end = line.find(name).unwrap() + name.len();
    r.column = u32::try_from(line[..end].encode_utf16().count()).unwrap();
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id)
}

// Fork src/resolution/index.ts:1633-1636, #2327.
#[test]
fn zit_dart_type_reference_to_self_is_dropped() {
    assert_eq!(type_reference(Language::Dart, "node", 2), None);
}

// Fork src/resolution/index.ts:1633-1636: only a target equal to the source is dropped.
#[test]
fn zit_dart_type_reference_from_another_class_is_kept() {
    assert_eq!(type_reference(Language::Dart, "other", 5).as_deref(), Some("node"));
}

// Fork src/resolution/index.ts:1633-1636: the self-reference rule is Dart-only.
#[test]
fn zit_java_type_reference_to_self_is_kept() {
    assert_eq!(type_reference(Language::Java, "node", 2).as_deref(), Some("node"));
}

// Fork src/resolution/index.ts:1633-1636: the self-reference rule applies only to references.
#[test]
fn zit_dart_call_to_self_is_kept() {
    assert_eq!(call(Language::Dart, "method", "retry", "    retry();").as_deref(), Some("method"));
}

// Fork src/resolution/index.ts:1716-1719 and name-matcher.ts:5347-5358,5365-5368.
#[test]
fn zit_dart_bare_chain_link_is_dropped() {
    assert_eq!(call(Language::Dart, "caller", "withPassword", "    LoginState().withEmail(e).withPassword(p);"), None);
}

// Fork src/resolution/name-matcher.ts:5347-5358,5365-5368: a receiver-less call is not a chain link.
#[test]
fn zit_dart_receiver_less_call_is_kept() {
    assert_eq!(call(Language::Dart, "caller", "withPassword", "    withPassword(p);").as_deref(), Some("method"));
}

// Fork src/resolution/name-matcher.ts:5344-5357: a spread is not a receiver.
#[test]
fn zit_dart_spread_call_is_kept() {
    assert_eq!(call(Language::Dart, "caller", "items", "    ...items()").as_deref(), Some("method"));
}

// Fork src/resolution/name-matcher.ts:5365-5368: the chain-link gate is Dart-only.
#[test]
fn zit_typescript_bare_chain_link_is_kept() {
    assert_eq!(call(Language::Typescript, "caller", "withPassword", "    LoginState().withEmail(e).withPassword(p);").as_deref(), Some("method"));
}
