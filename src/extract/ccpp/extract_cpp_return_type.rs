//! A C or C++ function's return type from its `type` field, normalized to a class name a method could be called on
//! (c-cpp.ts `extractCppReturnType` at 4fdda779). Constructors, destructors and conversion operators have none.

use crate::extract::cppmacro::normalize_cpp_return_type;
use ::tree_sitter::Node;

pub(super) fn extract_cpp_return_type(node: Node, source: &str) -> Option<String> {
    let ty = node.child_by_field_name("type")?;
    let units: Vec<u16> = source[ty.byte_range()].encode_utf16().collect();
    normalize_cpp_return_type(&units)
}
