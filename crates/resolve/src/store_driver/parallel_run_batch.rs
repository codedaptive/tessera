//! `ParallelRun::run_batch`: one batch resolved, on the pool or here, and written.

use super::may_pipeline::may_pipeline;
use super::parallel_run::ParallelRun;
use super::persist_resolved::persist_resolved;
use super::resolver_pool::BatchInFlight;
use ::shared::UnresolvedReference;
use ::store::StoreError;

impl ParallelRun<'_, '_> {
    /// Resolves `batch` (whose last row id is `last`) on the pool when it takes it (`resolve_pooled`; `begun` is the
    /// batch already begun there) and writes the outcome with `persist_resolved`, or else resolves and writes it here
    /// (`persist_sequential`). A pooled batch in the dependents phase whose edges `may_pipeline` allows has the next
    /// batch read before it is written (index.ts:2976-2984), and begun on the pool only when delivered with at least
    /// `fan_out_from` references (`read_ahead`, parallel_run_read_ahead.rs:10-14, 23-26; the fork's size gate,
    /// index.ts:3006-3007), and returned for `run_phase`.
    ///
    /// After the writes, the node ids whose supertype answers they changed go to the writer's context (for a pooled
    /// batch; `persist_batch` does it for its own) and to every pool worker, every batch, and `progress` gets the
    /// run's count.
    ///
    /// Errors: a store error the writer's context kept, checked before a pooled batch is written, or the first store
    /// error of the reads and writes; nothing of the batch is reported then.
    pub(super) fn run_batch(
        &mut self,
        dependents: bool,
        batch: &[UnresolvedReference],
        begun: Option<BatchInFlight>,
        last: i64,
        limit: usize,
    ) -> Result<Option<(Vec<UnresolvedReference>, Option<BatchInFlight>)>, StoreError> {
        let mut ahead = None;
        let ids = match self.resolve_pooled(batch, begun) {
            Some(resolved) => {
                if may_pipeline(dependents, &resolved) {
                    ahead = Some(self.read_ahead(last, limit)?);
                }
                if let Some(err) = self.ctx.take_error() {
                    return Err(err);
                }
                let ids = persist_resolved(self.store, batch, resolved, &mut self.out)?;
                self.ctx.forget_supertypes(ids.iter().map(String::as_str));
                ids
            }
            None => self.persist_sequential(batch)?,
        };
        // The pool-idle boundary: this batch written, the next not yet begun unless read ahead. The fork runs its WAL
        // backstop at this boundary (index.ts:3014-3025); this driver calls no WAL fold. A WAL fold on the writer is
        // not yet ruled on (store's note #13016: readers never pin the WAL, a fold later; tracked as
        // resolve-parallel-fold-wal); if it comes, it would run here, outside any write transaction.
        // The pool's readers (`Store::open_reader`) hold no read transaction between calls, so they never pin the
        // WAL and the pool has no reader reopen; the fork recycles its workers' connections for that reason
        // (resolver-pool.ts:387-422, index.ts:3027-3048).
        if let Some(pool) = &self.pool {
            pool.forget_supertypes(&ids);
        }
        (self.progress)(self.out.stats.total);
        Ok(ahead)
    }
}
