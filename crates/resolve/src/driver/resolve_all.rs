//! `ReferenceResolver::resolve_all`: resolve a batch of references and count the outcome.

use super::ReferenceResolver;
use ::resolve_base::types::ResolutionResult;
use ::shared::UnresolvedReference;

impl ReferenceResolver<'_> {
    /// Resolves every reference. Prerequisites (`imports`, `extends`, `implements`) go first, then the rest, and the
    /// results keep that order (fork `resolveAndPersist`'s prerequisite split and `mergeResults`). The stats count
    /// the total, the resolved and the unresolved, and the resolved per `ResolvedBy` text. It is
    /// `resolve_all_with_progress` with no one listening to the progress.
    pub fn resolve_all(&self, refs: &[UnresolvedReference]) -> ResolutionResult {
        self.resolve_all_with_progress(refs, &mut |_| {})
    }
}
