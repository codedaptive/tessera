//! Run frameworks in detection order, retaining their provenance and strict-greater tie order.

use super::{
    gate_framework_language::gate_framework_language, higher_confidence::higher_confidence,
    ReferenceResolver,
};
use crate::resolve::frameworks::FrameworkAttempt;
use crate::resolve::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    pub(super) fn framework_candidates(&self, r: &UnresolvedRef) -> FrameworkAttempt {
        let frameworks = self.frameworks_for(r.language);
        let mut best = None;
        for framework in &frameworks {
            let Some(mut result) =
                gate_framework_language(framework.resolve(r, self.ctx, &self.rust), r, self.ctx)
            else {
                continue;
            };
            result
                .metadata
                .get_or_insert_with(Default::default)
                .insert("framework".into(), framework.name().into());
            // The fork treats 0.9 as decisive: stop in discovery order rather than search for a higher score.
            if result.confidence >= 0.9 {
                return FrameworkAttempt {
                    best: Some(result),
                    finished: true,
                };
            }
            best = higher_confidence(best, Some(result));
        }
        FrameworkAttempt {
            best,
            finished: frameworks
                .iter()
                .any(|framework| framework.owns_reference(r, self.ctx)),
        }
    }
}
