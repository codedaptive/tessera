//! The pure halves of parallel resolution: one batch cut into chunks for the workers, never inside a run of one
//! file's references between two references at one site, and the chunks' results merged back in chunk order.

mod chunk_out;
mod merge_chunks;
mod plan_chunks;
pub(crate) use chunk_out::ChunkOut;
pub(crate) use merge_chunks::merge_chunks;
pub(crate) use plan_chunks::plan_chunks;
#[cfg(test)]
mod chunk_out_tests;
#[cfg(test)]
mod merge_chunks_tests;
#[cfg(test)]
mod plan_chunks_tests;
