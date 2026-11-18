//! `NameSubstringIndex`: distinct folded names and both native scan-order tie keys.

use std::collections::HashMap;

/// Store-owned, revision-scoped state. NUL separates names and cannot occur in an indexed name.
/// Full nodes are not retained: only selected hits are rehydrated from the current revision.
pub(in crate::database) struct NameSubstringIndex {
    pub(super) hay: String,
    /// Start of each distinct name, followed by the end of the haystack.
    pub(super) starts: Vec<usize>,
    /// Entry numbers grouped by distinct folded name.
    pub(super) groups: Vec<Vec<usize>>,
    /// (id, kind, character length, row id), in kind/file/start-line/id order.
    pub(super) entries: Vec<(String, String, usize, i64)>,
    /// Per kind-list shape: true is kind-index order, false is row id order, None keeps SQL.
    pub(super) orders: HashMap<Vec<String>, Option<bool>>,
}
