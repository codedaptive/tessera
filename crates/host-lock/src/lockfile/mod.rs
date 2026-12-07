//! Pid lock files and their atomic stale-lock takeover, as the fork's `lock-takeover`: a lock is created in
//! one step already complete (`create_lock_file`), judged stale from one read (`snapshot_lock`), and removed by
//! a non-owner only while it is still that very file, under a `.takeover` guard two takers cannot both hold
//! (`remove_lock_if_unchanged`). The server lock (`daemon`) and the project writer locks (`writer`) are taken
//! this way.

pub mod create_lock_file;
mod file_identity;
pub mod is_process_alive;
pub mod parent_pid;
mod lock_removal;
mod lock_snapshot;
pub mod process_start_time;
pub mod remove_lock_if_unchanged;
pub mod snapshot_lock;
mod with_takeover_guard;
pub mod write_exclusive_temp;
pub use create_lock_file::create_lock_file;
pub use is_process_alive::is_process_alive;
pub use parent_pid::parent_pid;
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
mod file_identity_tests;
#[cfg(test)]
mod is_process_alive_tests;
#[cfg(test)]
mod lock_removal_tests;
#[cfg(test)]
mod lock_snapshot_tests;
#[cfg(test)]
mod parent_pid_tests;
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
