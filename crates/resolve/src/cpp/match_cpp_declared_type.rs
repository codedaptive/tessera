//! `match_cpp_declared_type`: the type a C or C++ member or alias is declared with, by C++ name lookup.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_base_memo::CppBaseMemo;
use super::cpp_declared_name_refused::cpp_declared_name_refused;
use super::cpp_lookup::CppLookup;
use super::cpp_parent_scope::cpp_parent_scope;
use super::cpp_scopes_within::cpp_scopes_within;
use super::cpp_template_memo::CppTemplateMemo;
use super::cpp_type_named::cpp_type_named;
use super::cpp_type_segments::cpp_type_segments;
use super::cpp_using_lookup::cpp_using_lookup;
use super::cpp_using_memo::CppUsingMemo;
use super::seen_from::seen_from;
use super::sole_c_tail::sole_c_tail;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Node, NodeKind};

/// The type `r` names from inside its holder, or None for no edge (fork `matchCppDeclaredType` with the declared path
/// of `lookUpCppClass`, cpp-supertypes.ts:168-187, :263-334). Every declared-type reference is answered here; ordinary
/// name matching never sees one. The memos are the resolver's: template parameters by holder, `using`s by file and
/// the project's namespace aliases, class bases by class, macro renames by file.
///
/// Ported: a name refused before lookup (`cpp_declared_name_refused`: not a plain type name, a template parameter in
/// scope at the holder, a name a macro may rename) gets no edge. Else it is looked up from the holder's scope (an
/// alias's enclosing scope) and each scope around it short of the global one, a `::`-global name from the global
/// scope alone, a class scope with its bases, a qualified name by its longest spelled prefix and then a segment at a
/// time (`cpp_type_named`); then through the `using`s and namespace aliases written before it, and the global scope
/// (`cpp_using_lookup`); then, for one segment in C only, as the sole visible type of that name by its qualified tail
/// (0.7). Only types count, so a function or macro of the name is never a candidate, and the holder itself is no edge
/// (a list's own `next`).
///
/// Not ported, each giving no edge where the fork may link: an alias in the middle of a qualified name
/// (`Alias::Inner`, the fork's `classFound`); the namespace a macro opens (`macroQualifiedName`); the sole type found
/// by its qualified tail, which a name of several segments never gets (the fork tries it for C); the rename-first
/// lookup (`cMacroRename`, which needs `cppIncluders` and `isCppMacroDefinedAt`), so a name any header or the
/// holder's own source file renames gets no edge, both where the fork follows the rename and where the rename is in a
/// header the file does not include; the includer step (`definedByIncluder`, and the choice among declarations only an
/// including file could make).
pub(crate) fn match_cpp_declared_type(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    templates: &CppTemplateMemo,
    usings: &CppUsingMemo,
    bases: &CppBaseMemo,
    renames: &CMacroRenameMemo,
) -> Option<ResolvedRef> {
    let holder = ctx.get_node_by_id(&r.from_node_id)?;
    let written = r.reference_name.as_str();
    if cpp_declared_name_refused(written, &holder, ctx, templates, renames) {
        return None;
    }
    let (segments, _) = cpp_type_segments(written)?;
    let edge = |node: Node, confidence: f64, by: ResolvedBy| {
        (node.id != holder.id).then(|| ResolvedRef::new(r, &node.id, confidence, by))
    };
    let visible = |n: &Node| seen_from(n, &holder.file_path, &r.file_path, r.line, ctx);
    let lookup = CppLookup { ctx, bases, file: &holder.file_path, line: r.line, visible: &visible };
    let scopes = cpp_scopes_within(match holder.kind {
        NodeKind::TypeAlias => cpp_parent_scope(&holder.qualified_name),
        _ => holder.qualified_name.as_str(),
    });
    let global = written.starts_with("::");
    let global_scope = [String::new()];
    let lexical = if global { &global_scope[..] } else { &scopes[..scopes.len() - 1] };
    if let Some(found) = cpp_type_named(written, lexical, &lookup) {
        return edge(found?, 0.9, ResolvedBy::QualifiedName);
    }
    if let Some(found) = cpp_using_lookup(written, &segments, global, &scopes, usings, &lookup) {
        return edge(found?, 0.9, ResolvedBy::QualifiedName);
    }
    match segments.as_slice() {
        [name] => edge(sole_c_tail(name, &holder, ctx, &visible)?, 0.7, ResolvedBy::ExactMatch),
        _ => None,
    }
}
