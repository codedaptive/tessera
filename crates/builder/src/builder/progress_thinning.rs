//! `ProgressThinning`: what one `init` or `index` build last pushed, by which `keep` picks the reports worth a line.
//! A plain state type with no behaviour of its own, so it has no sibling test; `keep` is tested in
//! progress_thinning_keep_tests.rs.

use std::time::Instant;

use ::index::IndexPhase;

/// The last pushed report's phase, its whole percent (`current * 100 / total`, floored; `None` until a report with a
/// `total` is pushed in that phase), when the last report was pushed, and whether a pulse was pushed yet in this
/// build. One per build, starting empty: the first report of a build is always kept.
#[derive(Debug, Default)]
pub(super) struct ProgressThinning {
    pub(super) phase: Option<IndexPhase>,
    pub(super) percent: Option<usize>,
    pub(super) pushed_at: Option<Instant>,
    pub(super) pulsed: bool,
}
