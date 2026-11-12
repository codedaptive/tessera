//! Test support: `temp_dir` under the `fake_git::temp_dir` path, which the `crates/index/src/engine` tests
//! `classify_path_tests`, `engine_test_support`, `reconcile_tests` and `sync_repo_tests` import. New code uses
//! `git::temp_dir`.

pub use super::temp_dir::temp_dir;
