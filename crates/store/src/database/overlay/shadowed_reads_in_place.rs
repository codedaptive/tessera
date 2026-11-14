//! `ShadowedReads::in_place`.

use std::collections::HashMap;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// The overlay references that answer in place of a base row: overlay row id to the base row's id.
    pub(in crate::database) fn in_place(&self) -> &HashMap<i64, i64> {
        &self.in_place
    }
}
