//! A syntax node's named children, collected so a walk can index them and look ahead. The helper lives once in
//! extract-base (`tree_sitter::named_children`); COBOL reaches it through this name.

pub(crate) use ::extract_base::tree_sitter::named_children;
