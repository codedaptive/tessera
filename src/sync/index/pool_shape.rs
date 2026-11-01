//! `pool_shape`: the extraction pool's thread count and window for a build's or a sync's options.

use super::IndexOptions;

/// `(threads, window)` for `run_extraction_pool`: `options.threads`, or the machine's parallelism less one (the
/// calling thread writes) and at least one when it is 0; `options.window`, or four per thread when it is 0.
pub(in crate::sync) fn pool_shape(options: &IndexOptions) -> (usize, usize) {
    let threads = match options.threads {
        0 => std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1)),
        n => n,
    };
    let window = if options.window > 0 { options.window } else { threads * 4 };
    (threads, window)
}
