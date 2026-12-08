//! `RunLruMemo`: a bounded memo whose answers belong to one resolver run.

use ::resolve_base::lru_memo::LruMemo;

/// At most `capacity` answers by key, all written in `run`. Asked under any other run, it forgets
/// them and belongs to that run from then on, so an answer is only read by the run that wrote it.
pub(crate) struct RunLruMemo<V> {
    pub(super) run: u64,
    pub(super) capacity: usize,
    pub(super) answers: LruMemo<V>,
}
