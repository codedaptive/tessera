//! dartMemberRead, fork 4fdda779 languages/dart.ts:279-306.

use super::dart_in_misparsed_generic_call::dart_in_misparsed_generic_call;
use super::dart_next_named::dart_next_named;
use super::dart_selector_member::dart_selector_member;
use super::is_dart_call_selector::is_dart_call_selector;
use crate::tree_sitter::dart_prev_named;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// A member read (`x.area`, `s?.label`, `Config.instance`) as `<receiver>.<member>`, placed on the member's name:
/// reading a getter runs it (#2338). The receiver must be a plain name, the one shape whose type the resolver can
/// look up; a member that is called (`x.grow()`, or `x.grow<T>(y)` read as comparisons) is the call's. `parent` is
/// the walk's parent, None at a body's root.
pub(super) fn dart_member_read<'tree>(
    node: Node<'tree>,
    parent: Option<Node<'tree>>,
    source: &WalkSource<'_>,
) -> Option<(String, Node<'tree>)> {
    if node.kind() != "selector" {
        return None;
    }
    let member = dart_selector_member(node)?;
    let receiver = dart_prev_named(node).filter(|r| r.kind() == "identifier")?;
    let next = dart_next_named(node);
    if next.is_some_and(is_dart_call_selector) || dart_in_misparsed_generic_call(receiver, next, parent, source) {
        return None;
    }
    Some((format!("{}.{}", source.node_text(receiver), source.node_text(member)), member))
}
