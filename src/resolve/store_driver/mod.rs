//! The driver's writing side against the index database (the fork's `resolveAndPersistBatched`, the core): the
//! store's pending references resolved batch by batch over a `StoreContext`, their edges written, the failures
//! parked, the counts returned.

mod add_stats;
mod keep_stored_endpoints;
mod persist_batch;
mod resolve_store_references;
mod store_resolution;

pub use resolve_store_references::resolve_store_references;
pub use store_resolution::StoreResolution;

#[cfg(test)]
mod add_stats_tests;
#[cfg(test)]
mod keep_stored_endpoints_tests;
#[cfg(test)]
mod persist_batch_tests;
#[cfg(test)]
mod resolve_store_references_tests;
