//! `GoMemo::package_clause`.

use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;

use super::GoMemo;

impl GoMemo {
    /// The name `file`'s `package` clause gives its package (`::shared::go_package_clause`); `None` for a file that
    /// cannot be read or has no clause. Read once per file, a `None` included (fork
    /// `src/resolution/name-matcher.ts:26366-26390`, `goPackageClause`).
    pub(crate) fn package_clause(&self, ctx: &dyn ResolutionContext, file: &str) -> Option<Rc<str>> {
        if let Some(hit) = self.package_clauses.borrow().get(file) {
            return hit.clone();
        }
        let found = ctx
            .read_file(file)
            .and_then(|source| ::shared::go_package_clause(&source))
            .map(Rc::from);
        self.package_clauses.borrow_mut().insert(file.to_string(), found.clone());
        found
    }
}
