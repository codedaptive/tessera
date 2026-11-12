//! The driver's writing side against the index database (the fork's `resolveAndPersistBatched`, the core): the
//! store's pending references (all, or those of a set of files) resolved batch by batch over a `StoreContext`, their edges written, the failures
//! parked, the counts returned.

mod add_stats;
mod drive_phases;
mod keep_stored_endpoints;
mod persist_batch;
pub mod resolve_store_references;
pub mod resolve_store_references_in_files_with_progress;
pub mod resolve_store_references_with_progress;
mod store_resolution;
pub use resolve_store_references::resolve_store_references;
pub use resolve_store_references_in_files_with_progress::resolve_store_references_in_files_with_progress;
pub use resolve_store_references_with_progress::resolve_store_references_with_progress;
pub use store_resolution::StoreResolution;
#[cfg(test)]
mod add_stats_tests;
#[cfg(test)]
mod drive_phases_tests;
#[cfg(test)]
mod keep_stored_endpoints_tests;
#[cfg(test)]
mod persist_batch_tests;
#[cfg(test)]
mod resolve_store_references_tests;
#[cfg(test)]
mod resolve_store_references_with_progress_tests;
