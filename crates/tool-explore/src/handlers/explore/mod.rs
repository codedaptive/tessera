//! Registered explore, with call-local retrieval, source rendering and conservative delivery proof.

pub mod explore_definition;
mod flow;
mod gather;
mod rank;
mod rendering;
pub use explore_definition::explore_definition;
pub mod handle_explore;
pub use handle_explore::handle_explore;
mod build_explore;
pub use build_explore::build_explore;
mod build_explore_with_capabilities;
mod handle_explore_with_capabilities;
mod explore_parts;
mod explore_parts_answer;
#[cfg(test)]
mod explore_parts_answer_tests;
mod explore_parts_read;
mod explore_parts_settled;
#[cfg(test)]
mod explore_parts_tests;
pub(crate) use explore_parts::explore_parts;
pub(crate) use handle_explore_with_capabilities::handle_explore_with_capabilities;
#[cfg(test)]
mod assemble_explore_text_tests;
mod build_explore_blast;
#[cfg(test)]
mod build_explore_blast_tests;
mod build_explore_copybooks;
#[cfg(test)]
mod build_explore_copybooks_tests;
#[cfg(test)]
mod build_explore_empty_answer_tests;
mod build_explore_epilogue;
#[cfg(test)]
mod build_explore_epilogue_tests;
mod build_explore_miss;
#[cfg(test)]
mod build_explore_miss_tests;
mod build_explore_prefix;
#[cfg(test)]
mod build_explore_prefix_tests;
mod build_explore_relationships;
#[cfg(test)]
mod build_explore_relationships_tests;
#[cfg(test)]
mod build_explore_tests;
#[cfg(test)]
mod build_explore_with_capabilities_tests;
mod collect_explore_emission;
#[cfg(test)]
mod collect_explore_emission_tests;
#[cfg(test)]
mod explore_allocation_candidates_tests;
mod explore_blast_file_list;
#[cfg(test)]
mod explore_blast_file_list_tests;
#[cfg(test)]
mod explore_blast_more_tests;
#[cfg(test)]
mod explore_definition_tests;
#[cfg(test)]
mod explore_epilogue_reserve_tests;
mod explore_fallback_notes;
mod explore_file_limits;
#[cfg(test)]
mod explore_focus_note_tests;
#[cfg(test)]
mod explore_indirect_tests_tests;
mod explore_pointer_line;
#[cfg(test)]
mod explore_pointer_line_tests;
mod explore_prefix;
mod explore_summary;
#[cfg(test)]
mod explore_summary_tests;
#[cfg(test)]
mod explore_test_fixture;
mod explore_trimmed_files;
#[cfg(test)]
mod explore_trimmed_files_tests;
mod finish_explore;
#[cfg(test)]
mod finish_explore_tests;
#[cfg(test)]
mod handle_explore_tests;
#[cfg(test)]
mod handle_explore_with_capabilities_tests;
mod not_in_index_note;
#[cfg(test)]
mod not_in_index_note_tests;
#[cfg(test)]
mod observe_explore_selection_tests;
mod resolve_explore_file_limits;
#[cfg(test)]
mod resolve_explore_file_limits_tests;
mod start_explore_diagnostics;
#[cfg(test)]
mod start_explore_diagnostics_tests;
pub(crate) use explore_blast_file_list::explore_blast_file_list;
mod explore_blast_more;
pub(crate) use explore_blast_more::explore_blast_more;
mod explore_indirect_tests;
pub(crate) use explore_indirect_tests::explore_indirect_tests;
mod build_explore_empty_answer;
pub(crate) use build_explore_empty_answer::build_explore_empty_answer;
mod observe_explore_selection;
pub(crate) use observe_explore_selection::observe_explore_selection;
mod explore_focus_note;
pub(crate) use explore_focus_note::explore_focus_note;
mod explore_allocation_candidates;
pub(crate) use explore_allocation_candidates::explore_allocation_candidates;
mod explore_epilogue_reserve;
pub(crate) use explore_epilogue_reserve::explore_epilogue_reserve;
mod assemble_explore_text;
pub(crate) use assemble_explore_text::assemble_explore_text;
mod is_template_view_file;
#[cfg(test)]
mod is_template_view_file_tests;
pub(crate) use is_template_view_file::is_template_view_file;
mod explore_blast_where;
#[cfg(test)]
mod explore_blast_where_tests;
pub(crate) use explore_blast_where::explore_blast_where;
