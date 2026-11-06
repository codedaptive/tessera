//! `extract_rust_impl_item` through a native Rust extraction, at module scope and in a body (f2b04c92
//! tree-sitter.ts:8201-8276).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn extract(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        ..Native::bound("rust", Language::Rust)
    };
    extract_tree_sitter("src/probe.rs", source, &native)
}

/// The `implements` references of each struct named `name`, in declaration order, as (trait, line, column).
fn implements<'a>(result: &'a ExtractionResult, name: &str) -> Vec<Vec<(&'a str, u32, u32)>> {
    result
        .nodes
        .iter()
        .filter(|n| n.name == name && n.kind == NodeKind::Struct)
        .map(|n| {
            result
                .unresolved_references
                .iter()
                .filter(|r| r.from_node_id == n.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements))
                .map(|r| (r.reference_name.as_str(), r.line, r.column))
                .collect()
        })
        .collect()
}

// Pinned (tree-sitter.ts:8208-8245): the implementing type implements the trait's full text, at the trait.
#[test]
fn trait_impl_links_the_type_to_the_trait_text() {
    let result = extract("struct S {}\nimpl std::fmt::Display for S {}\nimpl From<u32> for S {}\n");
    assert_eq!(implements(&result, "S"), [vec![("std::fmt::Display", 2, 5), ("From<u32>", 3, 5)]]);
}

// Pinned (tree-sitter.ts:8211-8212): an inherent impl names no trait and links nothing.
#[test]
fn inherent_impl_links_nothing() {
    let result = extract("struct S {}\nimpl S {}\n");
    assert_eq!(implements(&result, "S"), [Vec::<(&str, u32, u32)>::new()]);
}

// Pinned (tree-sitter.ts:8219-8223): a generic implementing type is named by its base type.
#[test]
fn generic_implementing_type_is_found_by_its_base() {
    let result = extract("struct W<T> { v: T }\nimpl<T> Tr for W<T> {}\n");
    assert_eq!(implements(&result, "W"), [vec![("Tr", 2, 8)]]);
}

// Pinned (tree-sitter.ts:8228-8235, 8264-8275): a bare name binds the innermost scope's type, and a path binds only
// a file-scope type.
#[test]
fn bare_name_binds_lexically_and_a_path_binds_the_file_scope() {
    let source = "struct L {}\nfn f() {\n    struct L {}\n    impl A for L {}\n    impl B for crate::L {}\n}\n";
    let result = extract(source);
    assert_eq!(implements(&result, "L"), [vec![("B", 5, 9)], vec![("A", 4, 9)]]);
}
