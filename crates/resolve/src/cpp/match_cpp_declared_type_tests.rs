//! `match_cpp_declared_type`: C++ name lookup from a C or C++ holder and its no-edge cases.
//! Where this port ports a step, the expected answers follow the fork's `matchCppDeclaredType`/`lookUpCppClass`
//! (cpp-supertypes.ts:168-206, :263-334) and `lookupUnqualified`/`memberOf` (cpp-type-aliases.ts:578-614). The
//! no-edge cases for the steps not ported (macro renames, base members, includers, qualified and `using` lookups;
//! `match_cpp_declared_type.rs`) assert this port's answer, where the fork may link.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_template_memo::CppTemplateMemo;
use super::cpp_using_memo::CppUsingMemo;
use super::match_cpp_declared_type::match_cpp_declared_type;
use crate::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn cpp_ref(holder: &str, name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref(holder, name, EdgeKind::References.into(), file, language, line)
}

fn route(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<ResolvedRef> {
    match_cpp_declared_type(r, ctx, &CppTemplateMemo::default(), &CppUsingMemo::default(), &CMacroRenameMemo::default())
}

/// The route's answer: None no edge, else the target, confidence and strategy.
fn answer(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64, ResolvedBy)> {
    route(ctx, r).map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by))
}

fn decided(id: &str) -> Option<(String, f64, ResolvedBy)> {
    Some((id.into(), 0.9, ResolvedBy::QualifiedName))
}

fn linked(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<String> {
    ReferenceResolver::new(ctx).resolve_one(r).map(|edge| edge.target_node_id)
}

#[test]
fn zut_cpp_declared_nearest_above_changes_with_reference_line() {
    let mut ctx = MemoryContext::default();
    let file = "a.h";
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", file, Language::C, 1));
    ctx.add_node(node("early", NodeKind::TypeAlias, "T", "T", file, Language::C, 10));
    ctx.add_node(node("late", NodeKind::TypeAlias, "T", "T", file, Language::C, 30));
    for (line, expected) in [(40, "late"), (20, "early")] {
        assert_eq!(answer(&ctx, &cpp_ref("holder", "T", file, Language::C, line)), decided(expected));
    }
}

#[test]
fn zut_cpp_declared_own_file_above_beats_other_header() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("own", NodeKind::Struct, "T", "T", "a.h", Language::C, 10));
    ctx.add_node(node("other", NodeKind::Struct, "T", "T", "b.h", Language::C, 39));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 40)), decided("own"));
}

#[test]
fn zut_cpp_declared_inner_scope_beats_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Outer", "ns::Outer", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("inner", NodeKind::Struct, "Inner", "ns::Outer::Inner", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("global", NodeKind::Struct, "Inner", "Inner", "a.hpp", Language::Cpp, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "Inner", "a.hpp", Language::Cpp, 4)), decided("inner"));
}

#[test]
fn zut_cpp_declared_self_is_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "node", "node", "a.h", Language::C, 1));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "node", "a.h", Language::C, 2)), None);
}

#[test]
fn zut_cpp_declared_function_is_not_a_type_candidate() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "T", "a.h", Language::C, 2));
    let r = cpp_ref("holder", "T", "a.h", Language::C, 3);
    assert_eq!(answer(&ctx, &r), None);
    assert_eq!(linked(&ctx, &r), None);
}

#[test]
fn zut_unit_c_qualified_spelling_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "ns::T", "a.hpp", Language::Cpp, 2));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "ns::T", "a.hpp", Language::Cpp, 3)), None);
}

#[test]
fn zut_unit_c_prior_using_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "using std::T;\nstruct Owner { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 1));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 2)), None);
}

#[test]
fn zut_unit_c_alias_with_other_file_definition_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("alias", NodeKind::TypeAlias, "T", "T", "a.h", Language::C, 2));
    ctx.add_node(node("definition", NodeKind::Struct, "T", "T", "b.h", Language::C, 3));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 4)), None);
}

#[test]
fn zut_unit_c_inherited_scope_miss_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Class, "Child", "Child", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("base", NodeKind::Class, "Base", "Base", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 1));
    ctx.record_supertype("holder", "base");
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3)), None);
}

/// `struct Outer : Base { struct Inner { T *p; }; };` with `Base::T` and a global `T`: C++ finds `Base::T` through
/// `Outer`'s base before the global scope (fork `memberOf` on every class scope walked).
#[test]
fn zut_unit_c_enclosing_class_with_base_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("base", NodeKind::Struct, "Base", "Base", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("base_t", NodeKind::Struct, "T", "Base::T", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("outer", NodeKind::Struct, "Outer", "Outer", "a.hpp", Language::Cpp, 4));
    ctx.add_node(node("holder", NodeKind::Struct, "Inner", "Outer::Inner", "a.hpp", Language::Cpp, 5));
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 3));
    ctx.record_supertype("outer", "base");
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 6)), None);
}

/// `ns::Child : ns::Base` with `ns::Base::T` and `ns::T`: the base's `T` is found in `ns::Child` before `ns`.
#[test]
fn zut_unit_c_holder_base_shadows_namespace_scope_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("base", NodeKind::Class, "Base", "ns::Base", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("base_t", NodeKind::Struct, "T", "ns::Base::T", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("ns_t", NodeKind::Struct, "T", "ns::T", "a.hpp", Language::Cpp, 4));
    ctx.add_node(node("holder", NodeKind::Class, "Child", "ns::Child", "a.hpp", Language::Cpp, 5));
    ctx.record_supertype("holder", "base");
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 6)), None);
}

/// The control: `Outer` has no bases, so `Outer::T` is what `Outer::Inner` names, over the global `T`.
#[test]
fn zut_cpp_declared_enclosing_class_without_base_decides() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("outer", NodeKind::Struct, "Outer", "Outer", "a.hpp", Language::Cpp, 4));
    ctx.add_node(node("outer_t", NodeKind::Struct, "T", "Outer::T", "a.hpp", Language::Cpp, 5));
    ctx.add_node(node("holder", NodeKind::Struct, "Inner", "Outer::Inner", "a.hpp", Language::Cpp, 6));
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 7)), decided("outer_t"));
}

#[test]
fn zut_cpp_declared_template_parameter_names_no_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "template <typename T>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 2);
    holder.end_line = 4;
    ctx.add_node(holder);
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 5));
    let r = cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3);
    assert_eq!(answer(&ctx, &r), None);
    assert_eq!(linked(&ctx, &r), None);
}

#[test]
fn zut_cpp_declared_alias_uses_parent_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::TypeAlias, "Alias", "ns::Alias", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("parent", NodeKind::Enum, "T", "ns::T", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("nested", NodeKind::Struct, "T", "ns::Alias::T", "a.hpp", Language::Cpp, 1));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3)), decided("parent"));
}

#[test]
fn zut_cpp_declared_other_source_file_is_invisible() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("header", NodeKind::Struct, "T", "T", "a.h", Language::C, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.CPP", Language::C, 2));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)), decided("header"));
}

/// The only `T` is defined in another source file, which only a file including the holder's could see: the fork's
/// `definedByIncluder` (cpp-supertypes.ts:194-206) could link it, and that step is not ported.
#[test]
fn zut_unit_c_type_only_an_includer_could_see_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::Cpp, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.cc", Language::Cpp, 2));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.h", Language::Cpp, 3)), None);
}

#[test]
fn zut_cpp_declared_c_sole_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("c_type", NodeKind::Struct, "T", "unrelated::T", "a.h", Language::C, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "T", "a.c", Language::C, 2));
    assert_eq!(
        answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)),
        Some(("c_type".into(), 0.7, ResolvedBy::ExactMatch))
    );
}

#[test]
fn zut_cpp_declared_cpp_does_not_use_c_only_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "unrelated::T", "a.hpp", Language::Cpp, 2));
    let r = cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3);
    assert_eq!(answer(&ctx, &r), None);
    assert_eq!(linked(&ctx, &r), None);
}

#[test]
fn zut_unit_c_c_header_template_parameter_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.h", "template <typename T>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.h", Language::C, 2);
    holder.end_line = 4;
    ctx.add_node(holder);
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.h", Language::C, 5));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 3)), None);
}

#[test]
fn zut_unit_c_multiline_template_parameter_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "template <typename T,\n          typename U,\n          typename V,\n          typename W,\n          typename X>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 6);
    holder.end_line = 8;
    ctx.add_node(holder);
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 9));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 7)), None);
}

#[test]
fn zut_unit_c_without_template_head_links_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "\n\n\n\n\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 6);
    holder.end_line = 8;
    ctx.add_node(holder);
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 9));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 7)).as_deref(), Some("global"));
}

#[test]
fn zut_unit_c_macro_rename_in_other_header_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.h", "#define T Real\n");
    ctx.add_file("a.h", "struct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.h", Language::C, 1));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.h", Language::C, 2));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.h", Language::C, 3));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 1)), None);
}

#[test]
fn zut_unit_c_macro_rename_in_own_source_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.c", "#define T Real\nstruct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.c", Language::C, 2));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.c", Language::C, 3));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.c", Language::C, 4));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 2)), None);
}

#[test]
fn zut_unit_c_without_macro_rename_links_written_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.c", "\nstruct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.c", Language::C, 2));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.c", Language::C, 3));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.c", Language::C, 4));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 2)).as_deref(), Some("written"));
}

#[test]
fn zut_unit_c_dollar_name_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "$T", "$T", "a.hpp", Language::Cpp, 2));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "$T", "a.hpp", Language::Cpp, 3)), None);
}
