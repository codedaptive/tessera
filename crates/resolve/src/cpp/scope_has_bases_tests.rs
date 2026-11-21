//! `scope_has_bases`: a C/C++ class scope with a base, resolved or by name only.

use super::scope_has_bases::scope_has_bases;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_class_with_resolved_or_unresolved_base_has_bases() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("child", NodeKind::Class, "Child", "ns::Child", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("base", NodeKind::Class, "Base", "ns::Base", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("ext", NodeKind::Struct, "Ext", "Ext", "a.hpp", Language::Cpp, 3));
    ctx.record_supertype("child", "base");
    ctx.record_unresolved_supertype("ext", "std::exception");
    assert!(scope_has_bases("ns::Child", &ctx));
    assert!(scope_has_bases("Ext", &ctx));
}

#[test]
fn zut_base_free_class_namespace_or_other_language_has_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("plain", NodeKind::Struct, "Plain", "ns::Plain", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("base", NodeKind::Class, "Base", "Base", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("java", NodeKind::Class, "J", "J", "J.java", Language::Java, 1));
    ctx.record_supertype("java", "base");
    assert!(!scope_has_bases("ns::Plain", &ctx));
    assert!(!scope_has_bases("ns", &ctx));
    assert!(!scope_has_bases("J", &ctx));
}
