//! `resolve_fresh_settle_timeout_ms`: how long a sync still running at the `--fresh` bound is waited for after the
//! answer, CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS (fork 4fdda779 checkpoint.ts:76-87).

use super::bounded_ms::bounded_ms;

/// 10 minutes by default, since closing mid-sync leaves its files pending; at most 1 hour, so a mistyped value
/// cannot keep the process alive indefinitely.
pub(crate) fn resolve_fresh_settle_timeout_ms(raw: Option<&str>) -> u64 {
    bounded_ms(raw, 600_000, 3_600_000)
}
