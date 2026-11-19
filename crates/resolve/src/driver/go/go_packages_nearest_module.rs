//! `GoPackages::nearest_module`.

use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::module_config::{walk_to_go_module, GoModWalkEnd};

use super::{GoModule, GoPackages};

impl GoPackages {
    /// The module of the nearest `go.mod` at or above project-relative `dir` (`""` = the root), never above the
    /// project root; `None` when there is none. The walk (`walk_to_go_module`) stops at a directory already memoized
    /// and answers from the memo; every directory it reads is memoized, so each is read at most once (fork
    /// `src/resolution/index.ts:791-805`, `nearestGoModule`).
    pub(crate) fn nearest_module(&self, ctx: &dyn ResolutionContext, dir: &str) -> Option<Rc<GoModule>> {
        let (end, walked) = walk_to_go_module(ctx, dir, |d| self.module_by_dir.borrow().contains_key(d));
        let found = match end {
            GoModWalkEnd::Found { dir, module_path } => {
                Some(Rc::new(GoModule { module_path, root_dir: dir.to_string() }))
            }
            GoModWalkEnd::Root => None,
            GoModWalkEnd::Known(dir) => self.module_by_dir.borrow().get(dir).cloned().flatten(),
        };
        let mut memo = self.module_by_dir.borrow_mut();
        for walked_dir in walked {
            memo.insert(walked_dir.to_string(), found.clone());
        }
        found
    }
}
