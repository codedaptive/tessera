//! `GoPackages::nearest_module`.

use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::module_config::go_mod_module_path;

use super::{go_dir_of, GoModule, GoPackages};

impl GoPackages {
    /// The module of the nearest `go.mod` at or above project-relative `dir` (`""` = the root), never above the
    /// project root; `None` when there is none. Every directory the walk passes is memoized, so each is read at most
    /// once (fork `src/resolution/index.ts:791-805`, `nearestGoModule`).
    pub(crate) fn nearest_module(&self, ctx: &dyn ResolutionContext, dir: &str) -> Option<Rc<GoModule>> {
        let mut dir = dir.to_string();
        let mut walked = Vec::new();
        let found = loop {
            if let Some(hit) = self.module_by_dir.borrow().get(&dir) {
                break hit.clone();
            }
            let go_mod = if dir.is_empty() { "go.mod".to_string() } else { format!("{dir}/go.mod") };
            let found = ctx
                .read_file(&go_mod)
                .and_then(|text| go_mod_module_path(&text))
                .map(|module_path| Rc::new(GoModule { module_path, root_dir: dir.clone() }));
            let at_root = dir.is_empty();
            let parent = go_dir_of(&dir);
            walked.push(std::mem::replace(&mut dir, parent));
            if found.is_some() || at_root {
                break found;
            }
        };
        let mut memo = self.module_by_dir.borrow_mut();
        for walked_dir in walked {
            memo.insert(walked_dir, found.clone());
        }
        found
    }
}
