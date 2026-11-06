//! `ReferenceResolver::with_imports`.

use super::{ImportStrategy, ReferenceResolver};

impl<'a> ReferenceResolver<'a> {
    /// Adds the import strategy: it is asked before name matching, and its answers (and `admits`) feed the same
    /// confidence ranking.
    pub fn with_imports(mut self, imports: &'a dyn ImportStrategy) -> Self {
        self.imports = Some(imports);
        self
    }
}
