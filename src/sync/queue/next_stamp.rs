//! `next_stamp`: the submission stamp of the next job written.

/// The (milliseconds, count) stamp after `last` at `now_ms`: `now_ms` with count 0 once the clock has moved past
/// `last`, else `last` with its count one up. Stamps so only rise, also when two jobs are written in one
/// millisecond or the clock steps back, and QueueKit's claim (by stamp) gives jobs back in the order written.
pub(super) fn next_stamp(last: (i64, i32), now_ms: u64) -> (i64, i32) {
    let now = i64::try_from(now_ms).unwrap_or(i64::MAX);
    if now > last.0 {
        (now, 0)
    } else {
        (last.0, last.1.saturating_add(1))
    }
}
