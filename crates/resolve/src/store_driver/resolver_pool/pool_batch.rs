//! `PoolBatch`: what the pool holds of one begun batch until it is finished.

use std::iter::Enumerate;
use std::vec::IntoIter;

use super::ChunkOut;
use ::shared::UnresolvedReference;

/// One begun batch, from `begin_batch` until its `finish_batch` takes its outputs: the chunks not yet sent, each
/// tagged with its chunk index, the outputs received so far, and the ticks that arrived while another batch was
/// being finished, kept for its own `finish_batch` to report.
pub(super) struct PoolBatch {
    /// The batch's number, carried by its chunks and every answer to them.
    pub(super) id: u64,
    /// Chunks waiting for a free worker slot, in index order.
    pub(super) waiting: Enumerate<IntoIter<Vec<UnresolvedReference>>>,
    /// Outputs received, tagged with their chunk index, in arrival order.
    pub(super) outs: Vec<(usize, ChunkOut)>,
    /// Chunks not yet answered, sent or not.
    pub(super) left: usize,
    /// The `resolved` counts of this batch's ticks received before its `finish_batch` began, in arrival order.
    pub(super) ticks: Vec<usize>,
}
