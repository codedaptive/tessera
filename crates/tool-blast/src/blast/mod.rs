//! The blast radius of a diff: the seeds its changed lines hold, the dependents the walk reaches, and the report
//! that groups them. The store queries the walk runs (`BlastStore`, `IncomingEdge`) are tool-support's
//! `queries_shared`, re-exported here.

mod area;
mod area_signal;
mod area_tests;
mod area_tests_as_str;
mod blast_radius;
mod blast_report;
mod blast_walk_kinds;
mod changed_areas;
mod coarsen;
mod dir_label;
mod file_seeds;
mod file_seeds_add;
mod group_by_module;
mod hub_label;
mod impact_of_many;
mod impacted;
mod innermost;
mod is_test_only;
mod module;
mod outside_focus;
mod parent_dir;
mod seed;
mod seeds_for_file;
mod segment_owners;
mod set_aside_lines;
mod short_label;
mod span;
mod span_bounds;
mod walk_hit;
pub use area::Area;
pub use tool_support::queries_shared::{BlastStore, IncomingEdge};
pub use area_tests::AreaTests;
pub use blast_radius::blast_radius;
pub use blast_report::BlastReport;
pub use blast_walk_kinds::BLAST_WALK_KINDS;
pub use dir_label::dir_label;
pub use hub_label::hub_label;
pub use impacted::Impacted;
pub use module::Module;
pub use outside_focus::OutsideFocus;
pub use parent_dir::parent_dir;
pub use seed::Seed;
pub use short_label::short_label;
#[cfg(test)]
mod area_signal_tests;
#[cfg(test)]
mod area_tests_as_str_tests;
#[cfg(test)]
mod blast_radius_tests;
#[cfg(test)]
mod changed_areas_tests;
#[cfg(test)]
mod coarsen_tests;
#[cfg(test)]
mod dir_label_tests;
#[cfg(test)]
mod file_seeds_add_tests;
#[cfg(test)]
mod group_by_module_tests;
#[cfg(test)]
mod hub_label_tests;
#[cfg(test)]
mod impact_of_many_tests;
#[cfg(test)]
mod innermost_tests;
#[cfg(test)]
mod is_test_only_tests;
#[cfg(test)]
mod parent_dir_tests;
#[cfg(test)]
mod seeds_for_file_tests;
#[cfg(test)]
mod segment_owners_tests;
#[cfg(test)]
mod set_aside_lines_tests;
#[cfg(test)]
mod short_label_tests;
#[cfg(test)]
mod span_bounds_tests;
