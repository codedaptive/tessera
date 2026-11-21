//! Tests for appending macro calls and assigning their containing nodes.

use super::append_rust_macro_calls;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

const SOURCE: &str = "fn free() {\n    m!(free_call());\n}\n\
struct S;\nimpl S {\n    fn method(&self) {\n        m!(method_call());\n    }\n}\n\
fn outer() {\n    fn inner() {\n        m!(inner_call());\n    }\n}\n\
thread_local! { static X: Cell<u8> = Cell::new(0); }\n\
macro_rules! top { () => { top_call() }; }\n\
mod tests { macro_rules! local { () => { local_call() }; } }\n";

fn assert_owner(call_name: &str, kind: NodeKind, owner_name: &str) {
    let mut result = crate::extract_file("owners.rs", SOURCE, Language::Rust).unwrap();
    append_rust_macro_calls(&mut result, SOURCE);
    let matching: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_name == call_name)
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "{call_name}: {:?}",
        result.unresolved_references
    );
    let owner = result
        .nodes
        .iter()
        .find(|node| node.id == matching[0].from_node_id)
        .unwrap();
    assert_eq!((owner.kind, owner.name.as_str()), (kind, owner_name));
}

#[test]
fn free_function_owns_its_macro_call() {
    assert_owner("free_call", NodeKind::Function, "free");
}

#[test]
fn method_owns_its_macro_call() {
    assert_owner("method_call", NodeKind::Method, "method");
}

#[test]
fn innermost_nested_function_owns_its_macro_call() {
    assert_owner("inner_call", NodeKind::Function, "inner");
}

#[test]
fn file_owns_item_level_macro_call() {
    assert_owner("Cell::new", NodeKind::File, "owners.rs");
}

#[test]
fn file_owns_module_level_macro_rules_call() {
    assert_owner("top_call", NodeKind::File, "owners.rs");
}

#[test]
fn file_owns_macro_rules_inside_module() {
    assert_owner("local_call", NodeKind::File, "owners.rs");
}

#[test]
fn appended_refs_keep_kernel_shape_order_and_original_results() {
    let source = "fn owner() {\n    outside();\n    m!(first());\n    m!(second());\n}\n";
    let mut result = crate::extract_file("shape.rs", source, Language::Rust).unwrap();
    let original = result.clone();
    append_rust_macro_calls(&mut result, source);
    assert_eq!(result.nodes, original.nodes);
    assert_eq!(result.edges, original.edges);
    assert_eq!(
        &result.unresolved_references[..original.unresolved_references.len()],
        original.unresolved_references
    );
    let appended = &result.unresolved_references[original.unresolved_references.len()..];
    assert_eq!(appended.len(), 2);
    for (reference, name, line, column) in [
        (&appended[0], "first", 3, 7),
        (&appended[1], "second", 4, 7),
    ] {
        assert_eq!(
            (
                reference.reference_name.as_str(),
                reference.line,
                reference.column
            ),
            (name, line, column)
        );
        assert_eq!(
            reference.reference_kind,
            ReferenceKind::Edge(EdgeKind::Calls)
        );
        assert_eq!(
            (
                reference.file_path.as_ref(),
                reference.language,
                reference.candidates.as_ref(),
                reference.row_id
            ),
            (None, None, None, None)
        );
        let owner = result
            .nodes
            .iter()
            .find(|node| node.id == reference.from_node_id)
            .unwrap();
        assert_eq!(
            (owner.kind, owner.name.as_str()),
            (NodeKind::Function, "owner")
        );
    }
}

#[test]
fn excessive_macro_nesting_leaves_result_unchanged() {
    let mut result =
        crate::extract_file("clean.rs", "fn clean() { existing(); }", Language::Rust).unwrap();
    assert!(!result.unresolved_references.is_empty());
    let original = result.clone();
    let source = format!(
        "fn f() {{ m!({}g(){}); }}",
        "(".repeat(200_000),
        ")".repeat(200_000)
    );

    append_rust_macro_calls(&mut result, &source);

    assert_eq!(result.unresolved_references, original.unresolved_references);
    assert_eq!(result.nodes, original.nodes);
    assert_eq!(result.edges, original.edges);
}

#[test]
fn missing_file_node_prevents_all_appends() {
    let source = "fn owner() { m!(call()); }";
    let mut result = crate::extract_file("no_file.rs", source, Language::Rust).unwrap();
    result.nodes.retain(|node| node.kind != NodeKind::File);
    let original = result.clone();
    append_rust_macro_calls(&mut result, source);
    assert_eq!(result.unresolved_references, original.unresolved_references);
    assert_eq!(result.nodes, original.nodes);
    assert_eq!(result.edges, original.edges);
}
