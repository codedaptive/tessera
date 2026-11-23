//! `ChunkQueue::new`.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

use super::chunk_queue::ChunkQueue;
use super::queue_state::QueueState;

impl ChunkQueue {
    /// An open, empty queue for `workers` workers, numbered from 0.
    pub(crate) fn new(workers: usize) -> Self {
        ChunkQueue {
            state: Mutex::new(QueueState {
                chunks: VecDeque::new(),
                forgets: vec![VecDeque::new(); workers],
                next_seq: 0,
                closed: false,
            }),
            wake: Condvar::new(),
        }
    }
}
