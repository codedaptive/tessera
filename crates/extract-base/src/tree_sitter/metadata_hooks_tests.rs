use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, WalkerOptions,
};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::ReferenceKind;

#[test]
fn absent_metadata_hooks_leave_function_flags_absent_instead_of_false() {
    let result = run("fn f() {}", &Config::default());
    let f = named(&result, "f");
    assert!(
        f.signature.is_none()
            && f.is_exported.is_none()
            && f.is_async.is_none()
            && f.is_static.is_none()
    );
    assert!(
        f.is_abstract.is_none()
            && f.decorators.is_none()
            && f.return_type.is_none()
            && f.type_parameters.is_none()
    );
}

fn decorates_of(result: &ExtractionResult, from: &str) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(EdgeKind::Decorates)
        })
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

#[test]
fn a_decorator_before_a_member_decorates_it_across_a_comment_only_when_comments_are_stepped_over() {
    let source = "class C {\n    @Dec\n    // note\n    method() {}\n}";
    let plain = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            classes: &["class_declaration"],
            methods: &["method_definition"],
            ..Default::default()
        },
    );
    assert!(decorates_of(&plain, &named(&plain, "method").id).is_empty());
    let stepped = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            classes: &["class_declaration"],
            methods: &["method_definition"],
            options: || WalkerOptions {
                decorator_step_over: &["comment"],
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(
        decorates_of(&stepped, &named(&stepped, "method").id),
        vec![("Dec".to_string(), 2, 4)]
    );
}

fn ordered_refs(result: &ExtractionResult, from: &str) -> Vec<(String, ReferenceKind)> {
    let mut found: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from)
        .map(|r| (r.reference_name.clone(), r.reference_kind))
        .collect();
    found.dedup();
    found
}

#[test]
fn a_method_lists_its_type_refs_before_its_decorator_refs() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "class C {\n    @Dec\n    method(x: Foo) {}\n}",
        &CallableFixture {
            classes: &["class_declaration"],
            methods: &["method_definition"],
            ..Default::default()
        },
    );
    assert_eq!(
        ordered_refs(&result, &named(&result, "method").id),
        vec![
            ("Foo".to_string(), ReferenceKind::Edge(EdgeKind::References)),
            ("Dec".to_string(), ReferenceKind::Edge(EdgeKind::Decorates)),
        ]
    );
}

#[test]
fn a_class_lists_its_inheritance_refs_before_its_decorator_refs() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "@Dec class A extends B {}",
        &CallableFixture {
            classes: &["class_declaration"],
            ..Default::default()
        },
    );
    assert_eq!(
        ordered_refs(&result, &named(&result, "A").id),
        vec![
            ("B".to_string(), ReferenceKind::Edge(EdgeKind::Extends)),
            ("Dec".to_string(), ReferenceKind::Edge(EdgeKind::Decorates)),
        ]
    );
}
