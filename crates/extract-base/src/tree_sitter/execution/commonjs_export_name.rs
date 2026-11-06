//! The property a CommonJS export assignment binds a function to (f2b04c92 tree-sitter.ts:7336-7364, #1675).

use super::quoted_identifier;
use crate::shared::Language;
use ::tree_sitter::Node;

/// `exports.NAME = <value>`, `module.exports.NAME = <value>` or `exports["NAME"] = <value>`: NAME, when `value` is
/// the assignment's whole right-hand side. JS family only; None for any other assignment.
pub(crate) fn commonjs_export_name(
    assignment: Node,
    value: Node,
    source: &str,
    language: Language,
) -> Option<String> {
    if !matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    ) {
        return None;
    }
    let right = assignment.child_by_field_name("right")?;
    if right.byte_range() != value.byte_range() {
        return None;
    }
    let left = assignment
        .child_by_field_name("left")
        .filter(|l| matches!(l.kind(), "member_expression" | "subscript_expression"))?;
    let object = left.child_by_field_name("object")?;
    if !matches!(&source[object.byte_range()], "exports" | "module.exports") {
        return None;
    }
    if left.kind() == "subscript_expression" {
        return quoted_identifier(left.child_by_field_name("index"), source);
    }
    let property = left
        .child_by_field_name("property")
        .filter(|p| p.kind() == "property_identifier")?;
    Some(source[property.byte_range()].to_string())
}
