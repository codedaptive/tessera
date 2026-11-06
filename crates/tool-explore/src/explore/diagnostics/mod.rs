//! Observational diagnostics; disabled calls create no instrument.

mod attribute_source_bytes;
pub use attribute_source_bytes::attribute_source_bytes;
mod diagnostic_range_label;
use diagnostic_range_label::diagnostic_range_label;
mod diagnostic_flags;
#[cfg(test)]
mod diagnostic_range_label_tests;
use diagnostic_flags::diagnostic_flags;
mod diagnostic_number;
use diagnostic_number::diagnostic_number;
mod diagnostic_value_float;
use diagnostic_value_float::diagnostic_value_float;
mod diagnostic_value_integer;
use diagnostic_value_integer::diagnostic_value_integer;
mod diagnostic_value_text;
use diagnostic_value_text::diagnostic_value_text;
mod diagnostic_sink;
#[cfg(test)]
mod diagnostic_value_float_tests;
#[cfg(test)]
mod diagnostic_value_integer_tests;
#[cfg(test)]
mod diagnostic_value_text_tests;
use diagnostic_sink::DiagnosticSink;
mod explore_candidate_meta;
pub use explore_candidate_meta::ExploreCandidateMeta;
mod explore_diagnostic_file;
pub use explore_diagnostic_file::ExploreDiagnosticFile;
mod explore_diagnostics;
pub use explore_diagnostics::ExploreDiagnostics;
mod explore_diagnostics_build_report;
mod explore_diagnostics_emit;
mod explore_diagnostics_finish;
mod explore_diagnostics_finish_empty;
mod explore_diagnostics_note_candidate;
mod explore_diagnostics_note_session;
mod explore_diagnostics_record_dedup;
mod explore_diagnostics_record_funded;
mod explore_diagnostics_record_render;
mod explore_diagnostics_record_skip;
mod explore_diagnostics_record_spendable;
mod explore_diagnostics_set_allocation;
mod explore_diagnostics_set_low_value_filtered;
mod explore_diagnostics_set_max_files;
#[cfg(test)]
mod explore_diagnostics_set_max_files_tests;
mod explore_diagnostics_set_relevance_gate;
mod explore_diagnostics_set_score_floor;
mod explore_diagnostics_start;
mod explore_output_budget;
pub use explore_output_budget::ExploreOutputBudget;
mod get_explore_budget;
pub use get_explore_budget::get_explore_budget;
mod get_explore_output_budget;
pub use get_explore_output_budget::get_explore_output_budget;
mod render_diagnostic_files;
use render_diagnostic_files::render_diagnostic_files;
mod render_diagnostic_header;
use render_diagnostic_header::render_diagnostic_header;
mod render_diagnostic_table;
pub use render_diagnostic_table::render_diagnostic_table;
#[cfg(test)]
mod attribute_source_bytes_tests;
#[cfg(test)]
mod diagnostic_flags_tests;
#[cfg(test)]
mod diagnostic_number_tests;
#[cfg(test)]
mod explore_diagnostics_build_report_tests;
#[cfg(test)]
mod explore_diagnostics_emit_tests;
#[cfg(test)]
mod explore_diagnostics_finish_empty_tests;
#[cfg(test)]
mod explore_diagnostics_finish_tests;
#[cfg(test)]
mod explore_diagnostics_note_candidate_tests;
#[cfg(test)]
mod explore_diagnostics_note_session_tests;
#[cfg(test)]
mod explore_diagnostics_record_dedup_tests;
#[cfg(test)]
mod explore_diagnostics_record_funded_tests;
#[cfg(test)]
mod explore_diagnostics_record_render_tests;
#[cfg(test)]
mod explore_diagnostics_record_skip_tests;
#[cfg(test)]
mod explore_diagnostics_record_spendable_tests;
#[cfg(test)]
mod explore_diagnostics_set_allocation_tests;
#[cfg(test)]
mod explore_diagnostics_set_low_value_filtered_tests;
#[cfg(test)]
mod explore_diagnostics_set_relevance_gate_tests;
#[cfg(test)]
mod explore_diagnostics_set_score_floor_tests;
#[cfg(test)]
mod explore_diagnostics_start_tests;
#[cfg(test)]
mod explore_diagnostics_tests;
#[cfg(test)]
mod get_explore_budget_tests;
#[cfg(test)]
mod get_explore_output_budget_tests;
#[cfg(test)]
mod render_diagnostic_files_tests;
#[cfg(test)]
mod render_diagnostic_header_tests;
#[cfg(test)]
mod render_diagnostic_table_tests;
