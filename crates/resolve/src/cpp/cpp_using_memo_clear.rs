//! `CppUsingMemo::clear`.

use super::cpp_using_memo::CppUsingMemo;

impl CppUsingMemo {
    /// Forgets every file's lines, so the next ask reads the file again (fork `clearCppSupertypeMemos`,
    /// cpp-supertypes.ts:469-473).
    pub(crate) fn clear(&mut self) {
        self.lines.get_mut().clear();
    }
}
