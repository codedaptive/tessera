//! `SearchWriter::compact`.

use super::search_writer::SearchWriter;
use crate::shared::Node;

impl SearchWriter {
    /// Fold the delta tier into a new base: a `rebuild` from `nodes`, which must be every node the store holds now
    /// (the caller reads them from the store; the sidecar keeps no node columns to rebuild from). Readers move to the
    /// new base at their next generation check and load it whole, so a caller compacts when the delta has grown
    /// (`needs_compact`: the design's ~2% of the nodes) or the index is idle, not after every sync.
    ///
    /// Unlike `rebuild`, which rolls back a batch left open, this refuses to run inside one: a compaction between
    /// `begin` and `commit` would silently drop that batch's writes.
    pub fn compact(&mut self, nodes: &[Node]) -> Result<(), String> {
        if self.batch.is_some() {
            return Err("search sidecar: compact inside an open batch".to_string());
        }
        self.rebuild(nodes)
    }
}
