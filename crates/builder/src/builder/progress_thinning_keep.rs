//! `ProgressThinning::keep`: whether one progress report of an `init` or `index` build is pushed on the wire.

use std::time::{Duration, Instant};

use super::progress_thinning::ProgressThinning;
use ::index::IndexProgress;

/// The longest a build goes without pushing a report while it is reporting. The CLI's liveness watchdog
/// (cli-index with_command_supervision.rs:50-55) counts a report as life and kills the command after its timeout, 60 s
/// by default, polled at a fifth of it clamped to 50 ms..2 s; one report a second keeps it fed at a wire cost of one
/// line a second.
const PULSE_INTERVAL: Duration = Duration::from_secs(1);

impl ProgressThinning {
    /// Whether `report`, made at `now`, is pushed, updating what was last pushed when it is. Kept: a report whose phase
    /// differs from the last pushed one (its percent starts again); with a `total`, one whose whole percent differs
    /// from the last pushed one in this phase, or the last item (`current == total`); a scanning count (`total` 0)
    /// at 1 and at every 1000; the build's first pulse (`total` and `current` 0, in the phase already pushed); and any
    /// report at least `PULSE_INTERVAL` after the last pushed one, which renders nothing new but keeps the caller's
    /// watchdog fed while a percent takes long. Everything else is dropped.
    ///
    /// This keeps every line the CLI renders: its verbose progress (cli-index verbose_progress.rs) prints on a phase
    /// change, on a 5-point step from the last printed percent or the last item, and "N files found" at 1 and every
    /// 1000; its phase line (phase_line.rs) prints on a phase change. Each of those reports is kept here.
    pub(super) fn keep(&mut self, report: &IndexProgress, now: Instant) -> bool {
        let percent = (report.total > 0).then(|| report.current * 100 / report.total);
        let pulse = report.total == 0 && report.current == 0;
        let new_phase = self.phase != Some(report.phase);
        let due = self.pushed_at.is_none_or(|at| now.duration_since(at) >= PULSE_INTERVAL);
        let kept = new_phase
            || due
            || match percent {
                Some(percent) => self.percent != Some(percent) || report.current == report.total,
                None if pulse => !self.pulsed,
                None => report.current == 1 || report.current % 1000 == 0,
            };
        if !kept {
            return false;
        }
        if new_phase || percent.is_some() {
            self.percent = percent;
        }
        self.phase = Some(report.phase);
        self.pushed_at = Some(now);
        // A phase's first report can look like a pulse (`Scanning` starts at 0 of 0); it is kept as the phase change
        // and is not the build's first pulse.
        self.pulsed |= pulse && !new_phase;
        true
    }
}
