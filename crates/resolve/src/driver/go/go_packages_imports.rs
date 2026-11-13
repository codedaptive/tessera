//! `GoPackages::imports`.

use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;

use super::{go_file_imports, GoImport, GoPackages};

impl GoPackages {
    /// The names `file`'s imports bind (`go_file_imports`), empty for a file that cannot be read (fork
    /// `src/resolution/import-resolver.ts:2326-2379`, through the context's `getImportMappings`).
    pub(crate) fn imports(&self, ctx: &dyn ResolutionContext, file: &str) -> Rc<Vec<GoImport>> {
        if let Some(hit) = self.imports.borrow().get(file) {
            return Rc::clone(hit);
        }
        let found = Rc::new(ctx.read_file(file).map(|text| go_file_imports(&text)).unwrap_or_default());
        self.imports.borrow_mut().insert(file.to_string(), Rc::clone(&found));
        found
    }
}
