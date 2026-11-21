//! `CMacroRenameMemo::rename`.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_macro_memo::CppMacroMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

impl CMacroRenameMemo {
    /// The one name `name` is renamed to at `line` of `file`, by the file or by what it includes (fork `cMacroRename`,
    /// c-macro-renames.ts:76-105).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn rename(
        &self,
        name: &str,
        file: &str,
        line: u32,
        language: Language,
        ctx: &dyn ResolutionContext,
        includers: &CppIncluderMemo,
        macros: &CppMacroMemo,
        imports: &JsImportResolver,
    ) -> Option<String> {
        todo!()
    }
}
