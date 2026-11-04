//! A framework pass's best answer and whether ordinary strategies may run.

use crate::resolve::types::ResolvedRef;

pub(crate) struct FrameworkAttempt {
    pub(crate) best: Option<ResolvedRef>,
    pub(crate) finished: bool,
}
