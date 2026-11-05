//! `typedef enum { … } name;`, `typedef struct { … } name;` and `typedef union { … } name;` become the enum, struct
//! or union named after the typedef, so no second `<anonymous>` node mints beside the alias (the C and C++
//! extractors' identical `resolveTypeAliasKind`, c-cpp.ts at 4fdda779).

use crate::shared::NodeKind;
use ::tree_sitter::Node;

pub(super) fn c_type_alias_kind(node: Node) -> Option<NodeKind> {
    node.named_children(&mut node.walk()).find_map(|child| {
        child.child_by_field_name("body")?;
        match child.kind() {
            "enum_specifier" => Some(NodeKind::Enum),
            "struct_specifier" => Some(NodeKind::Struct),
            "union_specifier" => Some(NodeKind::Union),
            _ => None,
        }
    })
}
