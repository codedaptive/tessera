//! A C++ definition's trimmed name, using a template function's name child when present to omit its arguments
//! (c-cpp.ts `cppDefinedName` at 4fdda779).

use super::js_trimmed::js_trimmed;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

pub(super) fn cpp_defined_name(name: Node, source: &WalkSource<'_>) -> String {
    let own = (name.kind() == "template_function").then(|| name.child_by_field_name("name")).flatten();
    js_trimmed(source.node_text(own.unwrap_or(name))).to_string()
}
