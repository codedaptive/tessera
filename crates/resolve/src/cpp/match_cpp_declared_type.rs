//! `match_cpp_declared_type`: the type a C or C++ member or alias is declared with, by C++ name lookup.

use super::cpp_declared_named::cpp_declared_named;
use super::cpp_parent_scope::cpp_parent_scope;
use super::cpp_scopes_within::cpp_scopes_within;
use super::cpp_using_memo::CppUsingMemo;
use super::has_prior_using::has_prior_using;
use super::includer_may_define::includer_may_define;
use super::scope_has_bases::scope_has_bases;
use super::seen_from::seen_from;
use super::sole_c_tail::sole_c_tail;
use crate::is_plain_identifier::is_plain_identifier;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::type_parameters::{type_parameters_in_scope, TypeParameterMemo};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Language, Node, NodeKind};

/// The type `r` names from inside its holder (fork `matchCppDeclaredType` with the declared path of `lookUpCppClass`,
/// cpp-supertypes.ts:168-187, :263-334). None: this lookup does not decide, and the reference goes on to ordinary
/// routing. `Some(None)`: no edge. `Some(Some(edge))`: the type found.
///
/// A plain name only (a qualified spelling is not ported). A template parameter in scope at a C++ holder names no
/// type. Otherwise the holder's scope (an alias's enclosing scope) and each one around it short of the global scope
/// are looked in, the innermost first; a miss in a scope that is a class with bases is undecided (base members are not
/// ported), and so is a miss with a `using` or namespace alias written earlier in the holder's file (`using` lookups
/// are not ported). Then the global scope; then, in C only, the sole visible type of that name by its qualified tail
/// (0.7). Only types count, so a function or macro of the name is never a candidate, and the holder itself is no edge
/// (a list's own `next`). When nothing is found the answer is no edge, as the fork's, unless a type of one of the
/// looked-up spellings exists out of sight: the fork's includer step (`definedByIncluder`) could find that one and is
/// not ported, so it is undecided. Not ported either: a `#define` that renames the type (`cMacroRename`).
pub(crate) fn match_cpp_declared_type(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &TypeParameterMemo,
    usings: &CppUsingMemo,
) -> Option<Option<ResolvedRef>> {
    let holder = ctx.get_node_by_id(&r.from_node_id)?;
    let name = r.reference_name.as_str();
    if name.contains("::") || !is_plain_identifier(name) {
        return None;
    }
    // Fork `cppTemplateParameters` (cpp-type-aliases.ts:791-793, body `templateParametersAround` :494-513): C has no
    // templates.
    if holder.language == Language::Cpp
        && type_parameters_in_scope(&holder, ctx, memo).contains(name)
    {
        return Some(None);
    }
    let edge = |node: Node, confidence: f64, by: ResolvedBy| {
        (node.id != holder.id).then(|| ResolvedRef::new(r, &node.id, confidence, by))
    };
    let visible = |n: &Node| seen_from(n, &holder.file_path, &r.file_path, r.line, ctx);
    let look_in = |qualified: &str| cpp_declared_named(qualified, &holder.file_path, r.line, ctx, visible);
    let scope = match holder.kind {
        NodeKind::TypeAlias => cpp_parent_scope(&holder.qualified_name),
        _ => holder.qualified_name.as_str(),
    };
    for enclosing in cpp_scopes_within(scope).iter().filter(|s| !s.is_empty()) {
        if let Some(found) = look_in(&format!("{enclosing}::{name}")) {
            return found.map(|node| edge(node, 0.9, ResolvedBy::QualifiedName));
        }
        if scope_has_bases(enclosing, ctx) {
            return None;
        }
    }
    if has_prior_using(&holder.file_path, r.line, ctx, usings) {
        return None;
    }
    if let Some(found) = look_in(name) {
        return found.map(|node| edge(node, 0.9, ResolvedBy::QualifiedName));
    }
    if let Some(node) = sole_c_tail(name, &holder, ctx, visible) {
        return Some(edge(node, 0.7, ResolvedBy::ExactMatch));
    }
    (!includer_may_define(name, scope, ctx)).then_some(None)
}
