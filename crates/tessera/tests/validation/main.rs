//! The tessera crate's validation group (rule 11): tests that measure performance or accuracy, or run the shipped binary, built in release
//! (`scripts/test_one.sh`, GROUP=validation). `store_perf` times store-backed resolution over copies of the
//! workspace's crates; its tests are ignored and run by hand. `install_check` runs the shipped binary's install check
//! with a wall-clock wait. `version_binary` runs the built binary's version spellings. `process_slot` and `hold_slot`
//! are tests/cli's, included by path so this binary holds its own lock.

#[path = "../cli/hold_slot.rs"]
mod hold_slot;
mod install_check;
#[path = "../cli/process_slot.rs"]
mod process_slot;
mod store_perf;
mod version_binary;
