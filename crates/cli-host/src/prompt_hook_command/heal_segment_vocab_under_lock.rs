//! `heal_segment_vocab_under_lock`: the order of the MEDIUM tier's vocab heal (fork `index.ts` :2817-2846 at
//! `4fdda779`, `healSegmentVocabIfEmpty`).

/// Whether the segment vocabulary is usable: `true` when `vocab_empty` says it has rows already (or cannot say,
/// which the fork's `catch { return false }` reads as "not empty"), or when `heal` filled it under the index lock;
/// `false` when the lock is busy or cannot be taken, or `heal` answers false (an empty graph) or fails. The guard
/// `take_lock` returns is held across `heal` and dropped before the answer.
///
/// The emptiness check comes before the lock, as in the fork (:2818-2821): the server's builder holds `writer.pid`
/// for as long as it owns the project, so taking the lock first would answer false on a populated vocab whenever
/// a server owns it. `heal` re-checks emptiness under the lock itself (the fork's race check, :2830).
pub(super) fn heal_segment_vocab_under_lock<E, L>(
    vocab_empty: impl FnOnce() -> Result<bool, E>,
    take_lock: impl FnOnce() -> std::io::Result<Option<L>>,
    heal: impl FnOnce() -> Result<bool, E>,
) -> bool {
    if !vocab_empty().unwrap_or(false) {
        return true;
    }
    let Ok(Some(guard)) = take_lock() else {
        return false;
    };
    let healed = heal().unwrap_or(false);
    drop(guard);
    healed
}
