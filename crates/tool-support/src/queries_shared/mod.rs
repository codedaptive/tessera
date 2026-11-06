//! tool-support's modules from the tools lane.

mod declared_instance_confidence;
pub mod is_candidate_edge;
pub use declared_instance_confidence::DECLARED_INSTANCE_CONFIDENCE;
pub use is_candidate_edge::is_candidate_edge;
#[cfg(test)]
mod is_candidate_edge_tests;
