//! isDartFieldOrTopLevelEntry, fork 4fdda779 languages/dart.ts:128-140.

use super::is_dart_member_body::is_dart_member_body;
use ::tree_sitter::Node;

/// Whether an `initialized_identifier` declares a top-level variable or a field (its `declaration` sits in a
/// class's, mixin's, extension's or enum's body), not the second variable of a local declaration
/// (`for (var i = 0, j = n(); …)`), which a function body's walk covers.
pub(super) fn is_dart_field_or_top_level_entry(node: Node) -> bool {
    let Some(owner) = node.parent().filter(|l| l.kind() == "initialized_identifier_list").and_then(|l| l.parent())
    else {
        return false;
    };
    owner.kind() == "program"
        || (owner.kind() == "declaration" && owner.parent().is_some_and(|b| is_dart_member_body(b.kind())))
}
