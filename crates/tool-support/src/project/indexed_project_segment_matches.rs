//! `IndexedProject::segment_matches`: the names the segment vocabulary proposes for prompt words, each verified
//! against the store's nodes, up to a limit (the fork's `getSegmentMatches`, index.ts:2693-2781, with no path
//! focus). The verify loop is `verify_segment_names` (index.ts:2763-2780).

use std::collections::HashSet;
use std::sync::PoisonError;

use super::{IndexedProject, SegmentMatch};
use ::shared::{Node, NodeKind};

impl IndexedProject {
    /// The verified segment matches for `words`, at most `limit`, in the order the catalog proposes them.
    pub fn segment_matches(&self, words: &[String], limit: usize) -> Result<Vec<SegmentMatch>, String> {
        // The catalog lock is released before any store lookup.
        let proposed = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(self.graph.store())?;
            catalog.segment_seed_names(words)
        };
        verify_segment_names(proposed, limit, |name| {
            self.graph.store().nodes_by_name(name).map_err(|e| e.to_string())
        })
    }
}

/// Walks `proposed` in order until `limit` matches are kept: a repeated name is skipped without a lookup, a name
/// with no nodes or only file and import nodes is skipped (vocabulary rows are proposals; a deletion leaves them
/// behind), and a lookup error is returned at once. The representative is the first definition in lookup order.
pub(super) fn verify_segment_names(
    proposed: Vec<String>,
    limit: usize,
    mut nodes_by_name: impl FnMut(&str) -> Result<Vec<Node>, String>,
) -> Result<Vec<SegmentMatch>, String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for name in proposed {
        if out.len() >= limit {
            break;
        }
        if !seen.insert(name.clone()) {
            continue;
        }
        let nodes = nodes_by_name(&name)?;
        let Some(rep) = nodes.into_iter().find(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import)) else {
            continue;
        };
        out.push(SegmentMatch { name, kind: rep.kind, file_path: rep.file_path, start_line: rep.start_line });
    }
    Ok(out)
}
