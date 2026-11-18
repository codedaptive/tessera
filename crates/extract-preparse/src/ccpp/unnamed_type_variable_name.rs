//! Name an unnamed type after the first identifiable declarator in its defining declaration: the anonymous type in
//! `static struct { … } SPT;` has no tag to use as its name (c-cpp.ts `unnamedTypeVariableName` at 4fdda779).

use super::c_declarator_identifier::c_declarator_identifier;
use super::defining_declaration::defining_declaration;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub fn unnamed_type_variable_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.child_by_field_name("name").is_some() {
        return None;
    }
    let declaration = defining_declaration(node)?;
    let mut cursor = declaration.walk();
    let identifier = declaration
        .children_by_field_name("declarator", &mut cursor)
        .find_map(c_declarator_identifier)?;
    Some(source.node_text(identifier).to_string())
}
