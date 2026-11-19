//! The tessera crate's validation group (rule 11): tests that measure performance or accuracy, or run the shipped binary, built in release
//! (`scripts/test_one.sh`, GROUP=validation). `store_perf` times store-backed resolution over copies of the
//! workspace's crates; its tests are ignored and run by hand. `install_check` runs the shipped binary's install check
//! with a wall-clock wait.

mod install_check;
mod store_perf;
