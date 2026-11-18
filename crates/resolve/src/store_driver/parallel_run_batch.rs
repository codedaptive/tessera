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
    /// batch read and begun before it is written (`read_ahead`, index.ts:2976-2984), and returned for `run_phase`.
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
        // T3 (not ported here): the pool-idle boundary, this batch written and the next not yet begun unless read
        // ahead, where the fork's WAL backstop runs (index.ts:3014).
        if let Some(pool) = &self.pool {
            pool.forget_supertypes(&ids);
        }
        (self.progress)(self.out.stats.total);
        Ok(ahead)
    }
}
