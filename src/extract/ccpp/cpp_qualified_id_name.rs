//! The name a C++ `qualified_identifier` ends in, past its scopes (c-cpp.ts `cppQualifiedIdName` at 4fdda779);
//! none when the tree lacks one.

use ::tree_sitter::Node;

pub(super) fn cpp_qualified_id_name(qid: Node) -> Option<Node> {
    let mut name = Some(qid);
    while let Some(current) = name.filter(|n| n.kind() == "qualified_identifier") {
        name = current.child_by_field_name("name");
    }
    name
}
