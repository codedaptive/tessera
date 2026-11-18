//! Recognize a C++ `field_declaration` with a declarator that unwraps to a `function_declarator` and a direct
//! `number_literal` child reading `0`, as in `virtual int read(int key) = 0;`. A default argument's `0` sits inside
//! a parameter. The `virtual` keyword is not checked (c-cpp.ts `isCppPureVirtualMethodDecl` at 4fdda779).

use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub(super) fn is_cpp_pure_virtual_method_decl(node: Node, source: &WalkSource<'_>) -> bool {
    if node.kind() != "field_declaration" {
        return false;
    }
    let Some(mut declarator) = node.child_by_field_name("declarator") else {
        return false;
    };
    while matches!(declarator.kind(), "pointer_declarator" | "reference_declarator") {
        let Some(inner) = declarator.child_by_field_name("declarator").or_else(|| declarator.named_child(0)) else {
            return false;
        };
        declarator = inner;
    }
    declarator.kind() == "function_declarator"
        && node
            .named_children(&mut node.walk())
            .any(|child| child.kind() == "number_literal" && source.node_text(child) == "0")
}
