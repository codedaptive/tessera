//! `QueueState`: what the chunk queue holds behind its lock.

use std::collections::VecDeque;

use super::pool_message::ToWorker;

/// The waiting chunks and the forgets not yet handed out. Every chunk and every forget takes the next sequence
/// number when it is pushed, so a worker can tell which of its pending forgets came before the front chunk.
pub(super) struct QueueState {
    /// Chunks no worker has taken yet, each a `ToWorker::Chunk` with its sequence number, in push order.
    pub(super) chunks: VecDeque<(u64, ToWorker)>,
    /// By worker number: the forgets not yet handed to that worker, each with its sequence number, in push order.
    pub(super) forgets: Vec<VecDeque<(u64, Vec<String>)>>,
    /// The sequence number the next chunk or forget gets.
    pub(super) next_seq: u64,
    /// Set by `close`: every `recv` returns an error and nothing more is queued.
    pub(super) closed: bool,
}
