//! The type a Pascal local takes when it is written out as a routine type (tree-sitter.ts:798-804).

/// The declared type of a local written as a routine type (`procedure of object`, `reference to function: Integer`),
/// which no class stands for: a method given to it is a method pointer.
pub(crate) const PASCAL_ROUTINE_TYPE: &str = "procedure";
