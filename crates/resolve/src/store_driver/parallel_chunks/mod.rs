//! The pure halves of parallel resolution: one batch cut into file-aligned chunks for the workers, and the chunks'
//! results merged back in chunk order.

// Nothing calls these until the parallel store driver wires them in.
#![allow(dead_code)]

mod chunk_out;
mod merge_chunks;
mod plan_chunks;
#[cfg(test)]
mod chunk_out_tests;
#[cfg(test)]
mod merge_chunks_tests;
#[cfg(test)]
mod plan_chunks_tests;
