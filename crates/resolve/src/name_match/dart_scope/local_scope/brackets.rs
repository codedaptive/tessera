//! `Brackets`: the bracket pairs of the blanked Dart code, and where an offset sits among them.

/// Every bracket of the code (fork `Brackets`, `dart-local-scope.ts:466-473`), by index in order of offset: where it
/// is (`at`), the index of its partner (`partner`, `None` unpaired) and of the open bracket around it (`parent`).
#[derive(Debug, Default)]
pub(super) struct Brackets {
    pub(super) at: Vec<usize>,
    pub(super) partner: Vec<Option<usize>>,
    pub(super) parent: Vec<Option<usize>>,
}

impl Brackets {
    /// The index of the first bracket at or after offset `from` (fork `firstBracketFrom`, `:508-518`).
    pub(super) fn first_from(&self, from: usize) -> usize {
        self.at.partition_point(|&at| at < from)
    }

    /// The index of the bracket at offset `at` (fork `bracketIndexAt`, `:520-524`).
    pub(super) fn index_at(&self, at: usize) -> Option<usize> {
        let k = self.first_from(at);
        (self.at.get(k) == Some(&at)).then_some(k)
    }

    /// The index of the innermost open bracket around offset `at` (fork `innermostBracket`, `:526-532`): the last
    /// bracket before it when that one opens, else the one around that.
    pub(super) fn innermost(&self, code: &[u8], at: usize) -> Option<usize> {
        let k = self.first_from(at).checked_sub(1)?;
        if matches!(code[self.at[k]], b'(' | b'[' | b'{') {
            return Some(k);
        }
        self.parent[k]
    }
}
