//! A type name a C or C++ declaration writes (c-cpp.ts `CTypeName` at 4fdda779).

use ::tree_sitter::Node;

/// The name as references carry it, and the node it is read at.
pub(crate) struct CTypeName<'tree> {
    pub name: String,
    pub node: Node<'tree>,
}
