//! The member a Dart accessor selector names, as languages/dart.ts:293-296, 441-444 and 469-473 find it (fork
//! 4fdda779).

use super::dart_child::dart_child;
use ::tree_sitter::Node;

/// The `identifier` of the `.member` or `?.member` accessor inside `selector`; None for any other selector (an
/// argument part, type arguments, an index).
pub(super) fn dart_selector_member(selector: Node) -> Option<Node> {
    selector
        .named_children(&mut selector.walk())
        .find(|c| matches!(c.kind(), "unconditional_assignable_selector" | "conditional_assignable_selector"))
        .and_then(|accessor| dart_child(accessor, "identifier"))
}
