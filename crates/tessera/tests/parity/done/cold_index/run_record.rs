//! One cold index as the run-records file states it. A type with no behaviour has no sibling test;
//! read_run_records' tests prove how it is filled.
use super::Side;

/// One `run` line of the run-records file (read_run_records has the schema).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRecord {
    /// The run's place in the interleave, 1 to 4.
    pub order: u8,
    /// Which indexer ran.
    pub side: Side,
    /// The indexing command's exit status; a signal death is 128+signal.
    pub exit: i32,
    /// The run's wall clock in milliseconds.
    pub wall_ms: u64,
    /// User CPU seconds as /usr/bin/time -l printed them.
    pub user_s: String,
    /// System CPU seconds as /usr/bin/time -l printed them.
    pub sys_s: String,
    /// The maximum resident set size /usr/bin/time -l printed, in bytes.
    pub peak_rss_bytes: u64,
    /// `sysctl -n vm.loadavg` before the run, braces removed.
    pub load_start: String,
    /// `sysctl -n vm.loadavg` after the run, braces removed.
    pub load_end: String,
    /// The index's file count after the run; None when the drive could not read it.
    pub files: Option<u64>,
    /// The index's node count after the run; None when the drive could not read it.
    pub nodes: Option<u64>,
    /// The index's edge count after the run; None when the drive could not read it.
    pub edges: Option<u64>,
}
