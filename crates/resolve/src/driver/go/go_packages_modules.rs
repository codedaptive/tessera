//! `GoPackages::modules`.

use std::collections::HashSet;
use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;

use super::{go_dir_of, GoModule, GoPackages};

impl GoPackages {
    /// The project's Go modules: the root's nearest `go.mod`, and the nearest `go.mod` of every directory holding an
    /// indexed `.go` file, so a tree holding no indexed file adds none. A module in a `testdata`, `_`- or `.`-prefixed
    /// directory is left out: the go tool ignores those, so it serves only its own files (fork
    /// `src/resolution/index.ts:814-826`, `getGoModules`). Read once.
    pub(crate) fn modules(&self, ctx: &dyn ResolutionContext) -> Rc<Vec<GoModule>> {
        if let Some(found) = self.modules.borrow().as_ref() {
            return Rc::clone(found);
        }
        let mut dirs = vec![String::new()];
        let mut seen: HashSet<String> = dirs.iter().cloned().collect();
        for file in ctx.get_all_files().iter().filter(|f| f.ends_with(".go")) {
            let dir = go_dir_of(file);
            if seen.insert(dir.clone()) {
                dirs.push(dir);
            }
        }
        let mut modules: Vec<GoModule> = Vec::new();
        for dir in &dirs {
            if let Some(module) = self.nearest_module(ctx, dir) {
                if !is_ignored_dir(&module.root_dir) && !modules.contains(&module) {
                    modules.push(GoModule::clone(&module));
                }
            }
        }
        let modules = Rc::new(modules);
        *self.modules.borrow_mut() = Some(Rc::clone(&modules));
        modules
    }
}

/// Whether a path segment of `dir` is `testdata` or starts with `_` or `.`.
fn is_ignored_dir(dir: &str) -> bool {
    dir.split('/').any(|part| part == "testdata" || part.starts_with('_') || part.starts_with('.'))
}
