//! Per-symbol parts and the signatures skipped by the structure-map cap.
use crate::explore::source::SourcePart;
pub(crate) struct AdaptiveSource {
    pub parts: Vec<SourcePart>,
    pub focused: bool,
    pub dropped: usize,
}
