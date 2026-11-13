//! The blast radius of a diff: the seeds its changed lines hold, the dependents the walk reaches, and the report
//! that groups them, with the store queries the walk runs.

mod area;
mod area_tests;
mod area_tests_as_str;
mod blast_report;
mod blast_store;
mod blast_walk_kinds;
mod impacted;
mod incoming_edge;
mod module;
mod outside_focus;
mod seed;
pub use area::Area;
pub use area_tests::AreaTests;
pub use blast_report::BlastReport;
pub use blast_store::BlastStore;
pub use blast_walk_kinds::BLAST_WALK_KINDS;
pub use impacted::Impacted;
pub use incoming_edge::IncomingEdge;
pub use module::Module;
pub use outside_focus::OutsideFocus;
pub use seed::Seed;
#[cfg(test)]
mod area_tests_as_str_tests;
