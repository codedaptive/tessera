//! `ShadowedReads::edge_overrides`.

use std::collections::HashSet;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

impl ShadowedReads {
    /// The overridden base edge keys.
    pub(in crate::database) fn edge_overrides(&self) -> &HashSet<EdgeKey> {
        &self.edge_overrides
    }
}
