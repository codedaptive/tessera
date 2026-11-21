//! `CMacroRenameMemo::may_rename`.

use super::c_macro_rename_memo::CMacroRenameMemo;
use ::resolve_base::context::ResolutionContext;

impl CMacroRenameMemo {
    /// Whether some header, or `file` itself when it is not a header, defines `name` as another name (the index
    /// `cMacroRename` consults, c-macro-renames.ts:83-89). Which files include which and whether the macro is defined
    /// at the line asking are not read here, so this holds for every rename the index has, wherever it is written.
    pub(super) fn may_rename(&self, name: &str, file: &str, ctx: &dyn ResolutionContext) -> bool {
        !self.rename_candidates(name, file, ctx).is_empty()
    }
}
