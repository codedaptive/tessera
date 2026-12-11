//! `NameSubstringIndex`: distinct folded names and both native scan-order tie keys.

use std::collections::HashMap;
use std::sync::Mutex;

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
    /// Per kind-list shape: true is kind-index order, false is row id order, None keeps SQL. Behind its own lock,
    /// held only to read or insert a shape: the calibration query runs without it, so readers sharing the index
    /// never wait on each other's calibration here.
    pub(super) orders: Mutex<HashMap<Vec<String>, Option<bool>>>,
}
