//! `cpp_declared_name_refused`: whether a C or C++ declared-type name gets no edge before any lookup.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_template_memo::CppTemplateMemo;
use super::cpp_type_segments::cpp_type_segments;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether `name`, written in `holder`, is refused before lookup: not a plain, possibly qualified, type name
/// (`cpp_type_segments`, the fork's `cppTypeSegments` test, cpp-supertypes.ts:264-265), a name not written from the
/// global scope whose first segment is a template parameter in scope at the holder (the fork's `site.parameters`
/// test, cpp-supertypes.ts:267, from `cppTemplateParameters`), or a name a macro may rename
/// (`CMacroRenameMemo::may_rename`; the fork's rename-first lookup, cpp-supertypes.ts:180-181, is not ported).
pub(super) fn cpp_declared_name_refused(
    name: &str,
    holder: &Node,
    ctx: &dyn ResolutionContext,
    templates: &CppTemplateMemo,
    renames: &CMacroRenameMemo,
) -> bool {
    cpp_type_segments(name)
        .is_none_or(|(s, _)| !name.starts_with("::") && templates.parameters(holder, ctx).contains(&s[0]))
        || renames.may_rename(name, &holder.file_path, ctx)
}
