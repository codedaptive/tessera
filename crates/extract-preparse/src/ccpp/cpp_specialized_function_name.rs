//! The function an explicit specialization defines, without its template arguments: `Swap` for
//! `template <> void Swap<Foo>(Foo& a, Foo& b)` (c-cpp.ts `cppSpecializedFunctionName` at 4fdda779).

use super::cpp_defined_name::cpp_defined_name;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

pub(super) fn cpp_specialized_function_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "function_definition" {
        return None;
    }
    let mut declarator = node.child_by_field_name("declarator");
    while let Some(current) = declarator.filter(|d| matches!(d.kind(), "pointer_declarator" | "reference_declarator")) {
        declarator = current.child_by_field_name("declarator").or_else(|| current.named_child(0));
    }
    let inner = declarator
        .filter(|d| d.kind() == "function_declarator")?
        .child_by_field_name("declarator")
        .filter(|d| d.kind() == "template_function")?;
    Some(cpp_defined_name(inner, source))
}
