//! `GoScopeIndex`: a Go file's blocks and the names its functions declare.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::GoDecl;

/// What `read_go_scopes` reads from one blanked Go file (fork `GoScopeIndex`, `src/resolution/name-matcher.ts:
/// 3304-3317`; its `generic` flag is left out, nothing here reads it). Offsets are bytes into `code`.
pub(crate) struct GoScopeIndex {
    /// The source, comments and string contents blanked, offsets kept.
    pub(super) code: String,
    /// The offset each line starts at, the first line at index 0.
    pub(super) line_starts: Vec<usize>,
    /// Offsets of every `{` and `}`, in order.
    pub(super) events: Vec<usize>,
    /// Per event: the innermost block still open after it (its `{` offset), `None` at the top level.
    pub(super) open: Vec<Option<usize>>,
    /// Per `{` offset: its matching `}` offset.
    pub(super) close: HashMap<usize, usize>,
    /// Per name: every declaration of it.
    pub(super) decls: HashMap<String, Vec<GoDecl>>,
    /// Per name, read on demand: where each declaration binds it, as `(start, end, declaration)`.
    pub(super) scopes: RefCell<HashMap<String, Rc<Vec<(usize, usize, GoDecl)>>>>,
}
