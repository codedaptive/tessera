//! `BatchInFlight`: a batch begun on the pool and not yet finished.

/// What `begin_batch` hands `finish_batch`: the number the pool gave the batch. The batch's chunks, its outputs and
/// the ticks kept for it live in the pool (`PoolBatch`), so a slot freed while another batch finishes can take its
/// waiting chunks. Only the pool that began it may finish it.
pub(crate) struct BatchInFlight {
    pub(super) id: u64,
}
