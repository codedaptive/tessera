//! A framework pass's best answer and whether ordinary strategies may run.

use ::resolve_base::types::ResolvedRef;

pub(crate) struct FrameworkAttempt {
    pub(crate) best: Option<ResolvedRef>,
    pub(crate) finished: bool,
}
