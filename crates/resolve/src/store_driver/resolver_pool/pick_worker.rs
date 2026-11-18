//! `pick_worker`: which worker the next chunk goes to.

/// Chunks a worker holds at once: the one it resolves and the next, so it never waits for the caller between two
/// chunks, while the rest stay undispatched for whichever worker frees up first.
const MAX_IN_FLIGHT: usize = 2;

/// The worker with the fewest chunks in flight, the lowest number on a tie, among those holding fewer than
/// `MAX_IN_FLIGHT`; `None` when every worker is full. The fork's least-busy choice (resolver-pool.ts:346); its file
/// affinity (resolver-pool.ts:347-349) is left out because the chunks are file-aligned, so no file spans two chunks.
pub(super) fn pick_worker(in_flight: &[usize]) -> Option<usize> {
    in_flight
        .iter()
        .enumerate()
        .filter(|(_, held)| **held < MAX_IN_FLIGHT)
        .min_by_key(|(_, held)| **held)
        .map(|(worker, _)| worker)
}
