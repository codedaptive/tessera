//! `ReferenceResolver::resolve_all`: resolve a batch of references and count the outcome.

use super::is_prerequisite::is_prerequisite;
use super::ReferenceResolver;
use ::resolve_base::types::ResolutionResult;
use ::resolve_base::types::ResolutionStats;
use ::resolve_base::types::UnresolvedRef;
use ::shared::UnresolvedReference;

impl ReferenceResolver<'_> {
    /// Resolves every reference. Prerequisites (`imports`, `extends`, `implements`) go first, then the rest, and the
    /// results keep that order (fork `resolveAndPersist`'s prerequisite split and `mergeResults`). The stats count
    /// the total, the resolved and the unresolved, and the resolved per `ResolvedBy` text.
    pub fn resolve_all(&self, refs: &[UnresolvedReference]) -> ResolutionResult {
        let all: Vec<UnresolvedRef> = refs
            .iter()
            .map(|r| UnresolvedRef::from_reference(r, self.ctx))
            .collect();
        let (first, rest): (Vec<UnresolvedRef>, Vec<UnresolvedRef>) =
            all.into_iter().partition(is_prerequisite);
        let mut result = ResolutionResult::default();
        for r in first.into_iter().chain(rest) {
            match self.resolve_one(&r) {
                Some(found) => {
                    *result
                        .stats
                        .by_method
                        .entry(found.resolved_by.as_str().to_string())
                        .or_insert(0) += 1;
                    result.resolved.push(found);
                }
                None => result.unresolved.push(r),
            }
        }
        let (resolved, unresolved) = (result.resolved.len(), result.unresolved.len());
        result.stats = ResolutionStats {
            total: resolved + unresolved,
            resolved,
            unresolved,
            ..result.stats
        };
        result
    }
}
