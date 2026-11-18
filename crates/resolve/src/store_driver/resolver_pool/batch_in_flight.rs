//! `BatchInFlight`: a batch begun on the pool and not yet finished.

use std::iter::Enumerate;
use std::vec::IntoIter;

use super::ChunkOut;
use ::shared::UnresolvedReference;

/// What `begin_batch` hands `finish_batch`: the chunks not yet sent, each tagged with its chunk index, the chunks
/// each worker holds, and the outputs received so far. Only the pool that began it may finish it.
pub(crate) struct BatchInFlight {
    /// Chunks waiting for a free worker slot, in index order.
    pub(super) waiting: Enumerate<IntoIter<Vec<UnresolvedReference>>>,
    /// Chunks sent and not yet answered, by worker number.
    pub(super) in_flight: Vec<usize>,
    /// Outputs received, tagged with their chunk index, in arrival order.
    pub(super) outs: Vec<(usize, ChunkOut)>,
    /// Chunks not yet answered, sent or not.
    pub(super) left: usize,
}
