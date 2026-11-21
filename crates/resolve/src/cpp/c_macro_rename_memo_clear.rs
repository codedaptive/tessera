//! `CMacroRenameMemo::clear`.

use super::c_macro_rename_memo::CMacroRenameMemo;

impl CMacroRenameMemo {
    /// Forgets the header pass and every source file's names, so the next ask reads them again (fork
    /// `clearCMacroRenames`, c-macro-renames.ts:33-35).
    pub(crate) fn clear(&mut self) {
        *self.headers.get_mut() = None;
        self.sources.get_mut().clear();
    }
}
