//! `ShadowedReads::in_place_local`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// The overlay row id of the in-place row that answers as the base reference `base_id` (`in_place` read backwards),
    /// or `None` when no overlay row answers in its place. `in_place_references` pairs each base row with at most one
    /// overlay row, so the answer is unique; the map is a few rows, so it is scanned.
    pub(in crate::database) fn in_place_local(&self, base_id: i64) -> Option<i64> {
        self.in_place.iter().find(|(_, base)| **base == base_id).map(|(local, _)| *local)
    }
}
