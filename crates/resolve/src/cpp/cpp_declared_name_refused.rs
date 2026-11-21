//! `cpp_declared_name_refused`: whether a C or C++ declared-type name gets no edge before any lookup.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_template_memo::CppTemplateMemo;
use super::is_cpp_identifier::is_cpp_identifier;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether `name`, written in `holder`, is refused before lookup: outside the fork's identifier domain
/// (`is_cpp_identifier`; a qualified spelling among them), a template parameter in scope at the holder (the fork's
/// `site.parameters` test, cpp-supertypes.ts:267, from `cppTemplateParameters`), or a name a macro may rename
/// (`CMacroRenameMemo::may_rename`; the fork's rename-first lookup, cpp-supertypes.ts:180-181, is not ported).
pub(super) fn cpp_declared_name_refused(
    name: &str,
    holder: &Node,
    ctx: &dyn ResolutionContext,
    templates: &CppTemplateMemo,
    renames: &CMacroRenameMemo,
) -> bool {
    !is_cpp_identifier(name)
        || templates.parameters(holder, ctx).contains(name)
        || renames.may_rename(name, &holder.file_path, ctx)
}
