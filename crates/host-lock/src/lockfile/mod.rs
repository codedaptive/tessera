//! host-lock's modules from the server lane.

pub mod create_lock_file;
pub mod is_process_alive;
mod lock_removal;
mod lock_snapshot;
pub mod process_start_time;
pub mod remove_lock_if_unchanged;
pub mod snapshot_lock;
mod with_takeover_guard;
pub mod write_exclusive_temp;
pub use create_lock_file::create_lock_file;
pub use is_process_alive::is_process_alive;
pub use lock_removal::LockRemoval;
pub use lock_snapshot::LockSnapshot;
pub use process_start_time::process_start_time;
pub use remove_lock_if_unchanged::remove_lock_if_unchanged;
pub use snapshot_lock::snapshot_lock;
pub use with_takeover_guard::with_takeover_guard;
pub use write_exclusive_temp::write_exclusive_temp;
#[cfg(test)]
mod create_lock_file_tests;
#[cfg(test)]
mod is_process_alive_tests;
#[cfg(test)]
mod lock_removal_tests;
#[cfg(test)]
mod lock_snapshot_tests;
#[cfg(test)]
mod process_start_time_tests;
#[cfg(test)]
mod remove_lock_if_unchanged_tests;
#[cfg(test)]
mod snapshot_lock_tests;
#[cfg(test)]
mod with_takeover_guard_tests;
#[cfg(test)]
mod write_exclusive_temp_tests;
