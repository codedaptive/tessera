//! `ScalaSite::new`.

use std::cell::OnceCell;

use super::scala_site::ScalaSite;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

impl<'a> ScalaSite<'a> {
    /// The site of `r`, nothing read yet.
    pub(crate) fn new(r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext) -> ScalaSite<'a> {
        ScalaSite {
            r,
            ctx,
            shape: OnceCell::new(),
            binder: OnceCell::new(),
            imports: OnceCell::new(),
            imported_supertypes: OnceCell::new(),
            enclosing_types: OnceCell::new(),
        }
    }
}
