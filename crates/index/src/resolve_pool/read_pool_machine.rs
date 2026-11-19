//! Reads the machine (cores, memory, the database file). The `zit_` in `read_pool_machine_tests.rs` checks the
//! database size (a missing file is 0) and that parallelism is at least 1; the memory figure is validation.

use std::fs;
use std::num::NonZero;
use std::path::Path;
use std::thread;

use super::memory_budget_bytes::memory_budget_bytes;
use super::pool_machine::PoolMachine;

/// The machine as pool sizing sees it. A missing database counts as 0 bytes, so each worker is assumed to hold the
/// smallest estimate.
pub fn read_pool_machine(db_path: &Path) -> PoolMachine {
    PoolMachine {
        available_parallelism: thread::available_parallelism().map_or(1, NonZero::get),
        memory_budget: memory_budget_bytes(),
        db_size_bytes: fs::metadata(db_path).map_or(0, |metadata| metadata.len()),
    }
}
