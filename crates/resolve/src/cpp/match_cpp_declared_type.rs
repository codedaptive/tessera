//! `match_cpp_declared_type`: the type a C or C++ member or alias is declared with, by C++ name lookup.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_declared_name_refused::cpp_declared_name_refused;
use super::cpp_declared_named::cpp_declared_named;
use super::cpp_enclosing_lookup::cpp_enclosing_lookup;
use super::cpp_template_memo::CppTemplateMemo;
use super::cpp_using_memo::CppUsingMemo;
use super::has_prior_using::has_prior_using;
use super::seen_from::seen_from;
use super::sole_c_tail::sole_c_tail;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::Node;

/// The type `r` names from inside its holder, or None for no edge (fork `matchCppDeclaredType` with the declared path
/// of `lookUpCppClass`, cpp-supertypes.ts:168-187, :263-334). Every declared-type reference is answered here; ordinary
/// name matching never sees one. The memos are the resolver's: template parameters by holder, `using` lines and macro
/// renames by file.
///
/// Ported: a name in the fork's identifier domain that is neither a template parameter in scope at the holder (any
/// language: a C-labelled header can hold C++ templates) nor a name a macro may rename (`cpp_declared_name_refused`) is
/// looked up in the holder's scopes short of the global one (`cpp_enclosing_lookup`), then the global scope, then, in
/// C only, as the sole visible type of that name by its qualified tail (0.7). Only types count, so a function or macro
/// of the name is never a candidate, and the holder itself is no edge (a list's own `next`).
///
/// Not ported, each giving no edge where the fork may link: qualified lookup (a qualified spelling); the rename-first
/// lookup (`cMacroRename`, which needs `cppIncluders` and `isCppMacroDefinedAt`), so a name any header or the holder's
/// own source file renames gets no edge, both where the fork follows the rename and where the rename is in a header
/// the file does not include; base members (a miss in a class scope with bases); `using` lookups (a `using` or
/// namespace alias written earlier in the holder's file); the includer step (`definedByIncluder`, and the choice among
/// declarations only an including file could make).
pub(crate) fn match_cpp_declared_type(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    templates: &CppTemplateMemo,
    usings: &CppUsingMemo,
    renames: &CMacroRenameMemo,
) -> Option<ResolvedRef> {
    let holder = ctx.get_node_by_id(&r.from_node_id)?;
    let name = r.reference_name.as_str();
    if cpp_declared_name_refused(name, &holder, ctx, templates, renames) {
        return None;
    }
    let edge = |node: Node, confidence: f64, by: ResolvedBy| {
        (node.id != holder.id).then(|| ResolvedRef::new(r, &node.id, confidence, by))
    };
    let visible = |n: &Node| seen_from(n, &holder.file_path, &r.file_path, r.line, ctx);
    if let Some(found) = cpp_enclosing_lookup(name, &holder, r.line, ctx, &visible) {
        return edge(found?, 0.9, ResolvedBy::QualifiedName);
    }
    if has_prior_using(&holder.file_path, r.line, ctx, usings) {
        return None;
    }
    if let Some(found) = cpp_declared_named(name, &holder.file_path, r.line, ctx, &visible) {
        return edge(found?, 0.9, ResolvedBy::QualifiedName);
    }
    edge(sole_c_tail(name, &holder, ctx, visible)?, 0.7, ResolvedBy::ExactMatch)
}
