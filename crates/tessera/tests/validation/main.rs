//! The tessera crate's validation group (rule 11): tests that measure performance or accuracy, built in release
//! (`scripts/test_one.sh`, GROUP=validation). `store_perf` times store-backed resolution over copies of the
//! workspace's crates; its tests are ignored and run by hand.

mod store_perf;
