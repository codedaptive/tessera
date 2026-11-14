//! `ShadowedReads::paths`.

use std::collections::BTreeSet;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// The shadowed paths, in path order.
    pub(in crate::database) fn paths(&self) -> &BTreeSet<String> {
        &self.paths
    }
}
