//! The read-only resolver worker pool: workers each resolve chunks of a batch on their own store reader.

mod chunk_runner;
mod exit_guard;
mod merge_chunk_outs;
mod pick_worker;
mod pool_chunk_out;
mod pool_failed;
mod pool_message;
mod pool_worker;
mod resolve_chunk;
mod resolver_pool;
mod resolver_pool_drop;
mod resolver_pool_forget_supertypes;
mod resolver_pool_resolve_batch;
mod resolver_pool_start;
mod resolver_pool_start_with;
mod resolver_pool_workers;
mod store_chunk_runner;
mod store_worker;
pub use pool_failed::PoolFailed;
pub use resolver_pool::ResolverPool;
use pool_chunk_out::PoolChunkOut;

/// One chunk's output. `PoolChunkOut` mirrors P1's `ChunkOut` (`store_driver/parallel_chunks/chunk_out.rs`) and P3
/// swaps this alias for it; everything here names this alias, so that swap changes this line only.
pub type ChunkOut = PoolChunkOut;

#[cfg(test)]
mod chunk_runner_tests;
#[cfg(test)]
mod exit_guard_tests;
#[cfg(test)]
mod merge_chunk_outs_tests;
#[cfg(test)]
mod pick_worker_tests;
#[cfg(test)]
mod pool_chunk_out_tests;
#[cfg(test)]
mod pool_failed_tests;
#[cfg(test)]
mod pool_test_support;
#[cfg(test)]
mod pool_worker_tests;
#[cfg(test)]
mod resolve_chunk_tests;
#[cfg(test)]
mod resolver_pool_drop_tests;
#[cfg(test)]
mod resolver_pool_forget_supertypes_tests;
#[cfg(test)]
mod resolver_pool_resolve_batch_tests;
#[cfg(test)]
mod resolver_pool_start_tests;
#[cfg(test)]
mod resolver_pool_start_with_tests;
#[cfg(test)]
mod resolver_pool_tests;
#[cfg(test)]
mod resolver_pool_workers_tests;
#[cfg(test)]
mod store_chunk_runner_tests;
#[cfg(test)]
mod store_worker_tests;
