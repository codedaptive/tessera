//! `Suspect`: a candidate with no counted use, waiting on the unresolved-reference and text-mention checks.

use super::OrphanNode;
use crate::report::OrphanEntry;

/// A candidate with no counted use, and the entry it is listed under.
pub(super) struct Suspect {
    /// The candidate.
    pub(super) s: OrphanNode,
    /// Its entry, orphaned or guessed.
    pub(super) entry: OrphanEntry,
}
