//! `includer_may_define`: a non-alias C/C++ type spelled as the name in one of the walked scopes.

use super::includer_may_define::includer_may_define;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_type_spelled_in_a_walked_scope_counts() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("rep", NodeKind::Struct, "Rep", "ns::Table::Rep", "table.cc", Language::Cpp, 5));
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "other.c", Language::C, 1));
    assert!(includer_may_define("Rep", "ns::Table", &ctx));
    assert!(includer_may_define("T", "ns::Table", &ctx));
}

#[test]
fn zut_other_scope_alias_or_non_type_does_not_count() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("elsewhere", NodeKind::Struct, "T", "other::T", "b.cc", Language::Cpp, 1));
    ctx.add_node(node("alias", NodeKind::TypeAlias, "T", "T", "b.cc", Language::Cpp, 2));
    ctx.add_node(node("function", NodeKind::Function, "T", "ns::T", "b.cc", Language::Cpp, 3));
    ctx.add_node(node("java", NodeKind::Class, "T", "ns::T", "T.java", Language::Java, 1));
    assert!(!includer_may_define("T", "ns::Owner", &ctx));
}
