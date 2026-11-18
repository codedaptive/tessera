//! `SearchWriter::commit`.

use super::check_begin_meta::check_begin_meta;
use super::replay_batch::replay_batch;
use super::run_in_transaction::run_in_transaction;
use super::search_writer::SearchWriter;
use super::transaction_failure::TransactionFailure;
use crate::search::corpus::write_search_meta::write_search_meta;

impl SearchWriter {
    /// End the batch `begin` started, in one sidecar transaction (`run_in_transaction`), which takes the sidecar's
    /// write lock here: check the sidecar still holds the meta `begin` read (`check_begin_meta`), replay the held
    /// `replace_file` and `remove_file` calls in call order (`replay_batch`), bump the delta generation so readers
    /// reload the delta, write the live corpus totals, and commit the delta tier; the sidecar commits last. Readers
    /// take the sidecar as the truth: if its commit fails after the delta committed, the delta holds postings no live
    /// `search_docs` row names, and readers drop them.
    ///
    /// Every failure ends the batch. One before the delta commits rolls both back. A failed sidecar commit closes
    /// the writer's connections instead, since it may leave the connection's transaction state unknown; the next
    /// call opens them again.
    pub fn commit(&mut self) -> Result<(), String> {
        let (Some(handles), Some(batch), Some(begin)) =
            (self.handles.as_ref(), self.batch, self.begin_meta)
        else {
            return Err("search sidecar: commit without begin".to_string());
        };
        let pending = &self.pending;
        let outcome = run_in_transaction(handles.storage.as_ref(), &mut |rows| {
            check_begin_meta(rows, &begin)?;
            let mut meta = batch;
            replay_batch(rows, &handles.delta, &mut meta, pending)?;
            meta.delta_generation += 1;
            write_search_meta(rows, &meta)?;
            handles
                .delta
                .commit_batch()
                .map_err(|err| format!("search sidecar: committing the delta tier: {err}"))
        });
        match outcome {
            Ok(()) => {}
            Err(TransactionFailure::Commit(_)) => self.handles = None,
            Err(_) => self.abort_batch(),
        }
        self.batch = None;
        self.begin_meta = None;
        self.pending.clear();
        outcome.map_err(|failure| match failure {
            TransactionFailure::Block(err) => err,
            TransactionFailure::Begin(err) | TransactionFailure::Commit(err) => {
                format!("search sidecar: commit: {err}")
            }
        })
    }
}
