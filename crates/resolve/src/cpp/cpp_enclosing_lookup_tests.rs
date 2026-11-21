//! `cpp_enclosing_lookup`: the holder's scopes short of the global one, innermost first, stopping at a class with
//! bases (fork `lookUpCppClass`'s lexical step, cpp-supertypes.ts:274-278, with `memberOf` not ported).

use super::cpp_enclosing_lookup::cpp_enclosing_lookup;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn looked_up(ctx: &MemoryContext, holder: &str, name: &str) -> Option<Option<String>> {
    let holder = ctx.get_node_by_id(holder).expect("holder node");
    cpp_enclosing_lookup(name, &holder, 20, ctx, &|_: &Node| true).map(|n| n.map(|n| n.id))
}

fn cpp(id: &str, kind: NodeKind, qualified: &str) -> Node {
    node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, "a.hpp", Language::Cpp, 1)
}

#[test]
fn zut_enclosing_innermost_scope_first() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(cpp("holder", NodeKind::Struct, "ns::Outer::Inner"));
    ctx.add_node(cpp("outer_t", NodeKind::Struct, "ns::Outer::T"));
    ctx.add_node(cpp("ns_t", NodeKind::Struct, "ns::T"));
    assert_eq!(looked_up(&ctx, "holder", "T"), Some(Some("outer_t".into())));
}

#[test]
fn zut_enclosing_alias_starts_from_its_parent_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(cpp("holder", NodeKind::TypeAlias, "ns::Alias"));
    ctx.add_node(cpp("nested", NodeKind::Struct, "ns::Alias::T"));
    ctx.add_node(cpp("ns_t", NodeKind::Struct, "ns::T"));
    assert_eq!(looked_up(&ctx, "holder", "T"), Some(Some("ns_t".into())));
}

#[test]
fn zut_enclosing_global_scope_is_not_looked_in() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(cpp("holder", NodeKind::Struct, "ns::Owner"));
    ctx.add_node(cpp("global", NodeKind::Struct, "T"));
    assert_eq!(looked_up(&ctx, "holder", "T"), None);
}

#[test]
fn zut_enclosing_class_with_base_stops_with_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(cpp("base", NodeKind::Class, "Base"));
    ctx.add_node(cpp("holder", NodeKind::Class, "ns::Child"));
    ctx.add_node(cpp("ns_t", NodeKind::Struct, "ns::T"));
    ctx.record_supertype("holder", "base");
    assert_eq!(looked_up(&ctx, "holder", "T"), Some(None));
}
