//! `resolve_fresh_timeout_ms`: the `--fresh` wait's bound, CODEGRAPH_FRESH_TIMEOUT_MS (fork 4fdda779
//! checkpoint.ts:62-68).

use super::bounded_ms::bounded_ms;

/// 30 s by default; at most 10 minutes, so a mistyped value cannot hold an answer for long.
pub(crate) fn resolve_fresh_timeout_ms(raw: Option<&str>) -> u64 {
    bounded_ms(raw, 30_000, 600_000)
}
