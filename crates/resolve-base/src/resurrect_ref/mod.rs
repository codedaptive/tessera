//! resolve-base's modules from the resolve lane.

pub mod resurrect_ref_from_dropped_edge;
pub use resurrect_ref_from_dropped_edge::resurrect_ref_from_dropped_edge;
#[cfg(test)]
mod resurrect_ref_from_dropped_edge_tests;
