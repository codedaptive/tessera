//! `REEXPORT_MAX_DEPTH`: how deep a re-export chain is followed.

/// Re-export chains are followed this many modules deep. Real code rarely chains barrels more than two or three; eight
/// is a generous bound on the worst case.
pub const REEXPORT_MAX_DEPTH: usize = 8;
