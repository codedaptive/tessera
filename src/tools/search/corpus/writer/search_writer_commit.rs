//! `SearchWriter::commit`.

use super::search_writer::SearchWriter;
use crate::tools::search::corpus::pad_item::pad_item;
use crate::tools::search::corpus::pads_for::pads_for;
use crate::tools::search::corpus::write_search_meta::write_search_meta;

impl SearchWriter {
    /// End the batch `begin` started: top up the delta tier's padding (`pads_for`), bump the delta generation so
    /// readers reload the delta, write the totals, and commit the delta tier, then the sidecar. The sidecar commits
    /// last because readers take it as the truth: if it fails after the delta committed, the delta holds postings no
    /// live `search_docs` row names, and readers drop them.
    ///
    /// An error before the delta commits rolls both back. A failed sidecar commit closes the writer's connections
    /// instead: PersistenceKit may leave that transaction open with nothing to roll it back
    /// (docs/MOOT-KIT-ISSUES.md item 4), and closing the connection ends it; the next call opens them again.
    pub fn commit(&mut self) -> Result<(), String> {
        let (Some(handles), Some(meta)) = (self.handles.as_ref(), self.batch.as_mut()) else {
            return Err("search sidecar: commit without begin".to_string());
        };
        let prepared = (|| {
            let posted = handles.delta.document_count() as i64;
            let needed = pads_for(posted - meta.delta_pads);
            for index in meta.delta_pads..needed {
                let (id, tokens) = pad_item(index);
                handles
                    .delta
                    .index(&id, &tokens, "")
                    .map_err(|err| format!("search sidecar: padding the delta tier: {err}"))?;
            }
            meta.delta_pads = meta.delta_pads.max(needed);
            meta.delta_generation += 1;
            write_search_meta(handles.rows.as_ref(), meta)?;
            handles
                .delta
                .commit_batch()
                .map_err(|err| format!("search sidecar: committing the delta tier: {err}"))
        })();
        if let Err(err) = prepared {
            self.abort_batch();
            return Err(err);
        }
        let committed = handles
            .rows
            .commit_transaction()
            .map_err(|err| format!("search sidecar: commit: {err}"));
        self.batch = None;
        if committed.is_err() {
            self.handles = None;
        }
        committed
    }
}
