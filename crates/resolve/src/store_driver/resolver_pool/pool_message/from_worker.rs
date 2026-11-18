//! `FromWorker`: what a worker sends the pool.

use super::super::ChunkOut;

/// Every worker shares one outbox; each message names its worker. The pool acts on `Ready`, `OpenFailed` and `Tick`
/// by their variant and count alone; their other fields are there for whoever reads the message in a test or a
/// `{:?}`, hence the `dead_code` allowances on them.
#[derive(Debug)]
pub(crate) enum FromWorker {
    /// The worker opened its reader and built its resolver.
    Ready {
        #[allow(dead_code)]
        worker: usize,
    },
    /// The worker could not open its reader; it has stopped.
    OpenFailed {
        #[allow(dead_code)]
        worker: usize,
        #[allow(dead_code)]
        reason: String,
    },
    /// `resolved` more references of the current chunk are done.
    Tick {
        #[allow(dead_code)]
        worker: usize,
        resolved: usize,
    },
    /// Chunk `index` is resolved.
    Done { worker: usize, index: usize, out: ChunkOut },
    /// Chunk `index` met a store error.
    Failed { worker: usize, index: usize, reason: String },
    /// The worker's thread is ending, normally or by a panic.
    Exited { worker: usize },
}
