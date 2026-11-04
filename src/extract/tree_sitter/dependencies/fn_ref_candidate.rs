//! Captured values retain source positions and gate policy until the whole file is known.

use super::CaptureMode;
use crate::shared::UnresolvedReference;

pub(crate) struct FnRefCandidate {
    pub reference: UnresolvedReference,
    pub mode: CaptureMode,
    pub explicit: bool,
    pub skip_gate: bool,
    pub container: std::ops::Range<usize>,
}
