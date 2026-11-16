//! Same-file Python class lookup.

use super::python_ref_class;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:411-412, same-file branch.
#[test]
fn zut_unique_same_file_class_is_selected() {
    let mut ctx = MemoryContext::default();
    let mut class = node("own", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
    class.end_line = 2;
    ctx.add_node(class);
    let mut other = node("other", NodeKind::Class, "Base", "Base", "b.py", Language::Python, 1);
    other.end_line = 2;
    ctx.add_node(other);
    assert_eq!(python_ref_class("Base", "a.py", &ctx).map(|n| n.id), Some("own".into()));
}

// Fork name-matcher.ts:411-412 requires one same-file class, not an ambiguous or foreign one.
#[test]
fn zut_ambiguous_and_other_file_classes_are_not_selected() {
    let mut ctx = MemoryContext::default();
    for (id, file, line) in [("one", "a.py", 1), ("two", "a.py", 4), ("foreign", "b.py", 1)] {
        let mut class = node(id, NodeKind::Class, "Base", "Base", file, Language::Python, line);
        class.end_line = line + 1;
        ctx.add_node(class);
    }
    assert_eq!(python_ref_class("Base", "a.py", &ctx).map(|n| n.id), None);
    assert_eq!(python_ref_class("Base", "c.py", &ctx).map(|n| n.id), None);
}
