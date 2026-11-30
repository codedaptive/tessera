//! `ScopeFound`: a declaration a Pascal name reaches in scope, with how it was reached.

use ::resolve_base::types::ResolvedBy;
use ::shared::Node;

/// The declaration and the strategy and confidence its edge carries (the fork's `Found`, pascal-scope.ts:51-55).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ScopeFound {
    pub(super) node: Node,
    pub(super) resolved_by: ResolvedBy,
    pub(super) confidence: f64,
}
