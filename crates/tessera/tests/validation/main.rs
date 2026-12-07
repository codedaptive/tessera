//! The tessera crate's validation group (rule 11): tests that measure performance or accuracy, or run the shipped binary, built in release
//! (`scripts/test_one.sh`, GROUP=validation). `store_perf` times store-backed resolution over copies of the
//! workspace's crates; its tests are ignored and run by hand. `install_check` runs the shipped binary's install check
//! with a wall-clock wait. `resolve` holds the resolve lane's validation tests, all ignored and run by hand.
//! `server` holds the server lane's tests that run the built binary or read the real process table (its three procargs2 tests run neither). `process_slot`,
//! `hold_slot`, `repo` and `echo` are tests/cli's, included by path so this binary holds its own lock.

#[path = "../cli/echo.rs"]
mod echo;
#[path = "../cli/hold_slot.rs"]
mod hold_slot;
mod install_check;
mod index_parallel_resolution;
#[path = "../sync/index_parallel_resolution.rs"]
mod parallel_resolution_support;
#[path = "../sync/support.rs"]
mod support;
#[path = "../cli/process_slot.rs"]
mod process_slot;
#[path = "../cli/repo.rs"]
mod repo;
mod resolve;
mod server;
mod store_perf;
