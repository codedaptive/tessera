//! Reads the machine (cores, memory, the database file), so it has no unit test: the real reader is not a unit
//! test's subject. The sizing it feeds is tested through `PoolMachine` values.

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
