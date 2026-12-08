//! `SearchWriter::commit`.

use std::sync::Arc;

use super::check_begin_meta::check_begin_meta;
use super::replay_batch::replay_batch;
use super::run_in_transaction::run_in_transaction;
use super::search_writer::SearchWriter;
use super::transaction_failure::TransactionFailure;
use crate::search::corpus::write_search_meta::write_search_meta;

impl SearchWriter {
    /// End the batch `begin` started. The delta tier is opened first (`WriterHandles::open_delta`), which creates its
    /// file on the first commit. Both files' write locks are taken here: a sidecar transaction
    /// (`run_in_transaction`) checks the sidecar still holds the meta `begin` read (`check_begin_meta`), then opens
    /// the delta tier's transaction inside it, replays the held `replace_file` and `remove_file` calls in call order
    /// through both (`replay_batch`), bumps the delta generation so readers reload the delta, and writes the live
    /// corpus totals. The delta commits when that inner block ends; the sidecar commits last. Readers take the sidecar
    /// as the truth: if its commit fails after the delta committed, the delta holds postings no live `search_docs` row
    /// names, and readers drop them.
    ///
    /// Every failure ends the batch. A failure opening the delta keeps the connections. One before the delta commits
    /// rolls both back. A failed sidecar commit closes the writer's connections instead, since it may leave the
    /// connection's transaction state unknown; the next call opens them again. Whatever the outcome, the delta's Kit
    /// store drops any index it built from the tables while the delta transaction was open.
    pub fn commit(&mut self) -> Result<(), String> {
        let (Some(handles), Some(batch), Some(begin)) =
            (self.handles.as_mut(), self.batch, self.begin_meta)
        else {
            return Err("search sidecar: commit without begin".to_string());
        };
        let storage = Arc::clone(&handles.storage);
        let delta = match handles.open_delta(&self.sidecar) {
            Ok(delta) => delta,
            Err(err) => {
                self.abort_batch();
                return Err(err);
            }
        };
        let pending = &self.pending;
        let outcome = run_in_transaction(storage.as_ref(), &mut |rows| {
            check_begin_meta(rows, &begin)?;
            run_in_transaction(delta.storage.as_ref(), &mut |delta_rows| {
                let mut meta = batch;
                replay_batch(rows, &delta.store, delta_rows, &mut meta, pending)?;
                meta.delta_generation += 1;
                write_search_meta(rows, &meta)
            })
            .map_err(|failure| match failure {
                TransactionFailure::Block(err) => err,
                TransactionFailure::Begin(err) => {
                    format!("search sidecar: begin on the delta tier: {err}")
                }
                TransactionFailure::Commit(err) => {
                    format!("search sidecar: committing the delta tier: {err}")
                }
            })
        });
        delta.store.invalidate();
        if matches!(outcome, Err(TransactionFailure::Commit(_))) {
            self.handles = None;
        }
        self.abort_batch();
        outcome.map_err(|failure| match failure {
            TransactionFailure::Block(err) => err,
            TransactionFailure::Begin(err) | TransactionFailure::Commit(err) => {
                format!("search sidecar: commit: {err}")
            }
        })
    }
}
