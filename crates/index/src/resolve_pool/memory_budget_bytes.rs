//! Reads the machine (/proc, the cgroup files, `vm_stat`), so it has no unit test: the real reader is not a unit
//! test's subject. The parsers and the combining rule it calls are tested on text and values.

use std::fs;
use std::process::Command;

use super::cgroup_memory_available::cgroup_memory_available;
use super::darwin_memory_available::darwin_memory_available;
use super::meminfo_available::meminfo_available;
use super::memory_budget::memory_budget;

/// The memory budget of this machine in bytes: on Linux, available memory bounded by the cgroup headroom; on macOS,
/// the reclaimable-inclusive `vm_stat` figure; elsewhere 0, so the automatic pool size is no pool. An unreadable
/// `/proc/meminfo` counts as 0 free memory, so no pool, where the fork's freemem never fails.
pub(crate) fn memory_budget_bytes() -> u64 {
    if cfg!(target_os = "linux") {
        let free = fs::read_to_string("/proc/meminfo").ok().and_then(|meminfo| meminfo_available(&meminfo));
        return memory_budget(free.unwrap_or(0), cgroup_memory_available(&|path| fs::read_to_string(path).ok()), None);
    }
    if cfg!(target_os = "macos") {
        // std has no reader for the free page count the fork's freemem gives, so free memory is 0 and the budget is
        // the vm_stat figure alone. Unlike the fork, whose freemem never fails, a failed vm_stat means no pool.
        return memory_budget(0, None, vm_stat().as_deref().and_then(darwin_memory_available));
    }
    0
}

/// The text `/usr/bin/vm_stat` prints, or `None` when it cannot run, fails or prints something other than UTF-8.
/// Unlike the fork's call it has no time limit: std's `Command` offers none.
fn vm_stat() -> Option<String> {
    let output = Command::new("/usr/bin/vm_stat").output().ok().filter(|output| output.status.success())?;
    String::from_utf8(output.stdout).ok()
}
