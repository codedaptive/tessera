//! `ReferenceResolver::resolve_one`: resolve one reference.

use super::ReferenceResolver;
use crate::rust::RustCx;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// Resolves one reference (the fork's `resolveOneIn`): the strategies' answer, then the gates every answer obeys.
    /// Every answer passes the gates of `gate_answer`. Rust receiver chains normalize before any strategy or gate; the
    /// returned edge retains the original reference spelling.
    pub fn resolve_one(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if let Some(by_name) = crate::rust::receivers::rust_chained_call_by_name(
            r,
            RustCx {
                ctx: self.ctx,
                memo: &self.rust,
            },
        ) {
            return self.resolve_one(&by_name).map(|mut found| {
                found.original = r.clone();
                found
            });
        }
        self.gate_answer(self.resolve_one_inner(r), r)
    }
}
