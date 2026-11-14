//! `ShadowedReads::reference_overrides`.

use std::collections::HashSet;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::ReferenceKey;

impl ShadowedReads {
    /// The overridden base reference keys.
    pub(in crate::database) fn reference_overrides(&self) -> &HashSet<ReferenceKey> {
        &self.reference_overrides
    }
}
