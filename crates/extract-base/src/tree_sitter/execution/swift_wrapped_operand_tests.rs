//! Sibling tests for `swift_wrapped_operand` (f2b04c92 tree-sitter.ts:500-517, isSwiftCallWrapper 509,
//! swiftWrappedOperand 515) on native Swift parses.

use super::swift_wrapped_operand;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "func f() {\n    let a = !store.contains(x)\n    let b = try! A().b()\n    \
                      let c = await g()\n    let d: R = .success(1)\n    foo.bar()\n}\n";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The text of the operand `swift_wrapped_operand` finds under the node of `kind` written as `text`.
fn operand(kind: &str, text: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("swift", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the node");
        answer = Some(swift_wrapped_operand(node, &WalkSource::utf8(SOURCE)).map(|n| SOURCE[n.byte_range()].to_string()));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:510, 516: a `try` wrapper's operand is its `expr`.
#[test]
fn a_try_wraps_its_expr() {
    assert_eq!(operand("try_expression", "try! A()").as_deref(), Some("A()"));
}

// tree-sitter.ts:510, 516: an `await` wrapper's operand is its `expr`.
#[test]
fn an_await_wraps_its_expr() {
    assert_eq!(operand("await_expression", "await g()").as_deref(), Some("g()"));
}

// tree-sitter.ts:511, 516: a prefix operator's operand is its `target`.
#[test]
fn a_prefix_operator_wraps_its_target() {
    assert_eq!(operand("prefix_expression", "!store").as_deref(), Some("store"));
}

// tree-sitter.ts:511: an implicit member `.success` starts with `.` and wraps nothing.
#[test]
fn an_implicit_member_is_no_wrapper() {
    assert_eq!(operand("prefix_expression", ".success"), None);
}

// tree-sitter.ts:509-512: any other node is no wrapper.
#[test]
fn a_navigation_or_call_is_no_wrapper() {
    assert_eq!(operand("navigation_expression", "foo.bar"), None);
    assert_eq!(operand("call_expression", "foo.bar()"), None);
}
