//! Sibling tests for `peel_swift_call_wrappers` (f2b04c92 tree-sitter.ts:520-528) on native Swift parses.

use super::peel_swift_call_wrappers;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "func f() {\n    let a = !store.contains(x)\n    let b = try! A().b()\n    \
                      let c = try await g()\n    let d: R = .success(1)\n    foo.bar()\n}\n";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The kind and text `peel_swift_call_wrappers` leaves of the node of `kind` written as `text`.
fn peeled(kind: &str, text: &str) -> (String, String) {
    let mut answer = None;
    with_syntax("swift", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the node");
        let inner = peel_swift_call_wrappers(node, &WalkSource::utf8(SOURCE));
        answer = Some((inner.kind().to_string(), SOURCE[inner.byte_range()].to_string()));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:520-528: a prefix operator over a receiver peels to its operand.
#[test]
fn a_prefix_operator_peels_to_its_operand() {
    assert_eq!(peeled("prefix_expression", "!store"), ("simple_identifier".into(), "store".into()));
}

// tree-sitter.ts:520-528: `try!` peels to the expression it wraps.
#[test]
fn a_try_peels_to_its_expression() {
    assert_eq!(peeled("try_expression", "try! A()"), ("call_expression".into(), "A()".into()));
}

// tree-sitter.ts:522-526: the wrappers peel one after another, `try await g()` down to `g()`.
#[test]
fn stacked_try_and_await_peel_to_the_innermost_expression() {
    assert_eq!(peeled("try_expression", "try await g()"), ("call_expression".into(), "g()".into()));
}

// tree-sitter.ts:509-512: an implicit member's leading `.` is part of the name, not a wrapper.
#[test]
fn an_implicit_member_is_not_peeled() {
    assert_eq!(peeled("prefix_expression", ".success"), ("prefix_expression".into(), ".success".into()));
}

// tree-sitter.ts:520-528: a node that is no wrapper comes back as it is.
#[test]
fn a_node_that_is_no_wrapper_is_unchanged() {
    assert_eq!(peeled("navigation_expression", "foo.bar"), ("navigation_expression".into(), "foo.bar".into()));
}
