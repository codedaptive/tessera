//! Integration tests of the tools over a real index: `StoreGraph` reads, in a temp folder, what the store's writer
//! wrote, and every read and graph algorithm gives what `InMemoryGraph` gives for the same rows (`store_parity`);
//! a callers traversal over a few thousand nodes is timed (`store_timing`).

mod index;
mod project;
mod store_parity;
mod store_timing;
// The store lane's temp folder for integration tests, used as it is rather than copied (charter rule 6). These tests
// do not call all of it (`join`), hence the allow.
#[allow(dead_code)]
#[path = "../store/temp_dir.rs"]
mod temp_dir;
