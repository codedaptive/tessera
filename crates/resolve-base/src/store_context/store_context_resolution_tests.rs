//! `ResolutionContext` for `StoreContext` reads through a real store, so its cases are repo integration tests
//! (S-174), which belong beside crates/tessera/tests/resolve/store_context_resolution.rs. The pure parts are tested in
//! is_known_path_tests.rs, disk_entry_exists_tests.rs and lexical_path_within_root_tests.rs.
