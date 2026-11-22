//! `CppDeclaredMemos`: the resolver's memos a C or C++ declared-type lookup reads.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_base_memo::CppBaseMemo;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_macro_memo::CppMacroMemo;
use super::cpp_template_memo::CppTemplateMemo;
use super::cpp_using_memo::CppUsingMemo;
use ::resolve_base::import_resolver::JsImportResolver;

/// What `match_cpp_declared_type` reads, borrowed from the resolver that owns it: template parameters by holder,
/// `using`s by file and the project's namespace aliases, class bases by class, macro renames by file, each file's
/// includers, the preprocessor walk of each translation unit, and the import resolver that finds the file an
/// `#include` names.
pub(crate) struct CppDeclaredMemos<'a> {
    pub(crate) templates: &'a CppTemplateMemo,
    pub(crate) usings: &'a CppUsingMemo,
    pub(crate) bases: &'a CppBaseMemo,
    pub(crate) renames: &'a CMacroRenameMemo,
    pub(crate) includers: &'a CppIncluderMemo,
    pub(crate) macros: &'a CppMacroMemo,
    pub(crate) imports: &'a JsImportResolver,
}
