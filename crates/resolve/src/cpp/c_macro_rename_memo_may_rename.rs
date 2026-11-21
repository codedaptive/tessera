//! `CMacroRenameMemo::may_rename`.

use std::collections::HashSet;

use super::c_macro_header_renames::c_macro_header_renames;
use super::c_macro_rename_memo::CMacroRenameMemo;
use super::index_c_macro_renames::index_c_macro_renames;
use super::is_c_header_file::is_c_header_file;
use ::resolve_base::context::ResolutionContext;

impl CMacroRenameMemo {
    /// Whether some header, or `file` itself when it is not a header, defines `name` as another name (the index
    /// `cMacroRename` consults, c-macro-renames.ts:83-89). Which files include which and whether the macro is defined
    /// at the line asking are not read here, so this holds for every rename the index has, wherever it is written.
    pub(super) fn may_rename(&self, name: &str, file: &str, ctx: &dyn ResolutionContext) -> bool {
        if self.headers.borrow_mut().get_or_insert_with(|| c_macro_header_renames(ctx)).contains(name) {
            return true;
        }
        if is_c_header_file(file) {
            return false;
        }
        self.sources
            .borrow_mut()
            .entry(file.to_owned())
            .or_insert_with(|| {
                let mut names = HashSet::new();
                index_c_macro_renames(&ctx.read_file(file).unwrap_or_default(), &mut names);
                names
            })
            .contains(name)
    }
}
