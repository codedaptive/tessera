//! `PoolBatch`: what the pool holds of one begun batch until it is finished.

use super::ChunkOut;

/// One begun batch, from `begin_batch` until its `finish_batch` takes its outputs: the outputs received so far, how
/// many chunks are still unanswered, and the ticks that arrived while another batch was being finished, kept for its
/// own `finish_batch` to report. Its chunks are on the pool's queue.
pub(super) struct PoolBatch {
    /// The batch's number, carried by its chunks and every answer to them.
    pub(super) id: u64,
    /// Outputs received, tagged with their chunk index, in arrival order.
    pub(super) outs: Vec<(usize, ChunkOut)>,
    /// Chunks not yet answered, taken by a worker or not.
    pub(super) left: usize,
    /// The `resolved` counts of this batch's ticks received before its `finish_batch` began, in arrival order.
    pub(super) ticks: Vec<usize>,
}
