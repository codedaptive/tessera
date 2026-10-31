//! `ReferenceResolver::new`.

use super::ReferenceResolver;
use crate::resolve::context::ResolutionContext;

impl<'a> ReferenceResolver<'a> {
    /// A resolver over `ctx` with name matching only; add an import strategy with `with_imports`.
    pub fn new(ctx: &'a dyn ResolutionContext) -> Self {
        ReferenceResolver { ctx, imports: None }
    }
}
