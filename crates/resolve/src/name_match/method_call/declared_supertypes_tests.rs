//! The supertypes a class declaration names.

use super::declared_supertypes::declared_supertypes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_swift_type_through_all_its_declarations() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {}\nprotocol Marker {}\nclass Leaf: Base {}\nextension Leaf: Marker {}\n",
    )]);
    let leaf = node_at(&ctx, "Sources/A/T.swift", 3);
    assert_eq!(declared_supertypes(&leaf, &ctx), ["Base", "Marker"]);
}

#[test]
fn a_kotlin_head_and_a_language_not_read_yet() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/A.kt", "class A : Base(), Marker {\n}\n");
    ctx.add_file("a/a.py", "class A(Base):\n    pass\n");
    let kt = node(
        "k",
        NodeKind::Class,
        "A",
        "A",
        "a/A.kt",
        Language::Kotlin,
        1,
    );
    let py = node(
        "p",
        NodeKind::Class,
        "A",
        "A",
        "a/a.py",
        Language::Python,
        1,
    );
    assert_eq!(declared_supertypes(&kt, &ctx), ["Base", "Marker"]);
    assert!(declared_supertypes(&py, &ctx).is_empty());
}
