//! `ShadowedReads::with_stat_paths`.

use std::collections::BTreeSet;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// This set with `stat_paths`: the shadowed paths whose overlay record is a stat record, so the base's content
    /// there stays visible. The caller leaves those paths' base nodes out of `nodes`.
    pub(in crate::database) fn with_stat_paths(self, stat_paths: BTreeSet<String>) -> Self {
        ShadowedReads { stat_paths, ..self }
    }
}
