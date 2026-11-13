//! The pinned tree-sitter-pascal grammar (S-5 (2): `=0.10.2`, the revision the fork's wasm was built from).

/// The Pascal grammar the walker parses with.
pub fn pascal_grammar() -> ::tree_sitter::Language {
    tree_sitter_pascal::LANGUAGE.into()
}
