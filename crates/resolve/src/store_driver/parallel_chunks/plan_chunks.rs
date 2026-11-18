//! `plan_chunks`: one batch cut into file-aligned chunks for the workers.

use std::ops::Range;

use ::shared::UnresolvedReference;

/// Cuts `batch` into contiguous ranges, in order, covering `0..batch.len()` once, never splitting a run of
/// consecutive references with the same `file_path` (two missing paths count as the same).
///
/// Greedy: before a run is added, the open chunk is closed if it is not empty and the run would take it past
/// `max`; the run is added whole; the chunk closes once it holds `max` or more. A `max` of 0 behaves as 1.
///
/// The fork's `resolveBatch` cuts fixed `CHUNK_SIZE` (500) slices regardless of file. Here the chunks follow files
/// because the Rust resolver's per-reference memo sets are keyed by the reference, its file included: a file kept
/// on one worker meets its references, and fills those sets, in the same order a single-threaded run does.
pub(crate) fn plan_chunks(batch: &[UnresolvedReference], max: usize) -> Vec<Range<usize>> {
    let max = max.max(1);
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut run_start = 0;
    while run_start < batch.len() {
        let path = &batch[run_start].file_path;
        let run_end = run_start + batch[run_start..].iter().take_while(|r| &r.file_path == path).count();
        if run_start > start && run_end - start > max {
            chunks.push(start..run_start);
            start = run_start;
        }
        if run_end - start >= max {
            chunks.push(start..run_end);
            start = run_end;
        }
        run_start = run_end;
    }
    if start < batch.len() {
        chunks.push(start..batch.len());
    }
    chunks
}
