//! dartEnclosingTypeName, fork 4fdda779 languages/dart.ts:353-367.

use ::tree_sitter::Node;

/// The `name` of the nearest class, mixin, extension, extension type or enum around `node`; None when there is
/// none, or when the nearest one has no name.
pub(super) fn dart_enclosing_type_name<'s>(node: Node, source: &'s str) -> Option<&'s str> {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if matches!(
            p.kind(),
            "class_definition" | "mixin_declaration" | "extension_declaration" | "extension_type_declaration" | "enum_declaration"
        ) {
            return p.child_by_field_name("name").map(|name| &source[name.byte_range()]);
        }
        parent = p.parent();
    }
    None
}
