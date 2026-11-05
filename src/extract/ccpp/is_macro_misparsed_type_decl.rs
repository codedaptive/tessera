//! `class MACRO Name { … }` misparses to a `function_definition` whose type is a bodiless class or struct specifier
//! and whose declarator is no `function_declarator`; the class body is unrecoverable, so the node is dropped
//! (c-cpp.ts `isMacroMisparsedTypeDecl` at 4fdda779).

use ::tree_sitter::Node;

pub(super) fn is_macro_misparsed_type_decl(node: Node) -> bool {
    let Some(ty) = node.child_by_field_name("type") else {
        return false;
    };
    if !matches!(ty.kind(), "class_specifier" | "struct_specifier")
        || ty.named_children(&mut ty.walk()).any(|c| c.kind() == "field_declaration_list")
    {
        return false;
    }
    node.child_by_field_name("declarator").is_none_or(|d| d.kind() != "function_declarator")
}
