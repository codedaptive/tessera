//! `GoScopes`: the Go scope indexes read in one resolver run.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use super::GoScopeIndex;

/// Per file, its `GoScopeIndex` (`None` for a file that cannot be read), holding at most 64 files: references arrive
/// file by file, so a few files' worth is all a pass revisits (fork `goScopeIndex`,
/// `src/resolution/name-matcher.ts:3408-3419`). One instance serves one `ResolutionContext`.
#[derive(Default)]
pub(crate) struct GoScopes {
    pub(super) indexes: RefCell<HashMap<String, Option<Rc<GoScopeIndex>>>>,
    /// The cached files, oldest first: the next to go when a 65th arrives.
    pub(super) order: RefCell<VecDeque<String>>,
}
