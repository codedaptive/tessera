//! `ShadowedReads::with_in_place`.

use std::collections::HashMap;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// This set with `in_place`: the overlay row id of each overlay reference that answers at a base reference's
    /// position, mapped to that base row's id.
    pub(in crate::database) fn with_in_place(self, in_place: HashMap<i64, i64>) -> Self {
        ShadowedReads { in_place, ..self }
    }
}
