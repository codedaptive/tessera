//! Byte-preserving source-span rendering, delivery proof and bounded completeness metadata.

mod bias_header_symbols;
pub use bias_header_symbols::bias_header_symbols;
mod cluster_header;
pub(crate) use cluster_header::cluster_header;
mod elided_body_note;
pub use elided_body_note::elided_body_note;
mod elided_symbol_ref;
pub use elided_symbol_ref::ElidedSymbolRef;
mod elided_wanted_spans;
pub use elided_wanted_spans::elided_wanted_spans;
mod epilogue_options;
pub use epilogue_options::EpilogueOptions;
mod explore_completeness_notes;
pub use explore_completeness_notes::explore_completeness_notes;
mod explore_partial_file;
pub use explore_partial_file::ExplorePartialFile;
mod explore_wanted_span;
pub use explore_wanted_span::ExploreWantedSpan;
mod file_section_header;
pub use file_section_header::file_section_header;
mod fit_explore_epilogue;
pub use fit_explore_epilogue::fit_explore_epilogue;
mod fitted_epilogue;
pub use fitted_epilogue::FittedEpilogue;
mod format_gap_marker;
pub use format_gap_marker::format_gap_marker;
mod header_symbols;
pub use header_symbols::HeaderSymbols;
mod join_parts_with_named_gaps;
pub use join_parts_with_named_gaps::join_parts_with_named_gaps;
mod number_source_lines;
mod render_source_range;
pub use render_source_range::render_source_range;
mod room_for_lines;
pub use room_for_lines::room_for_lines;
mod shortest_unique_suffixes;
pub use shortest_unique_suffixes::shortest_unique_suffixes;
mod source_part;
pub use source_part::SourcePart;
mod source_view;
pub use source_view::SourceView;
mod source_line_cost;
mod source_view_line;
mod source_view_line_count;
mod source_view_new;
mod source_view_render;
pub use source_line_cost::source_line_cost;
mod rendered_span_cost;
pub use rendered_span_cost::rendered_span_cost;
mod head_window_of;
pub use head_window_of::head_window_of;
mod centered_window_of;
pub use centered_window_of::centered_window_of;
mod window_to_ceiling;
pub use window_to_ceiling::window_to_ceiling;
mod prove_emitted_ranges;
pub use prove_emitted_ranges::prove_emitted_ranges;
mod fill_source_parts;
use fill_source_parts::fill_source_parts;
mod min_window_lines;
pub use min_window_lines::MIN_WINDOW_LINES;
mod spine_window;
pub use spine_window::SPINE_WINDOW;
mod bare_gap_marker;
pub use bare_gap_marker::BARE_GAP_MARKER;
mod symbols_between_ranges;
pub use symbols_between_ranges::symbols_between_ranges;
mod symbols_not_in_ranges;
pub use symbols_not_in_ranges::symbols_not_in_ranges;
#[cfg(test)]
mod bias_header_symbols_tests;
#[cfg(test)]
mod centered_window_of_tests;
#[cfg(test)]
mod cluster_header_tests;
#[cfg(test)]
mod elided_body_note_tests;
#[cfg(test)]
mod elided_wanted_spans_tests;
#[cfg(test)]
mod explore_completeness_notes_tests;
#[cfg(test)]
mod file_section_header_tests;
#[cfg(test)]
mod fill_source_parts_tests;
#[cfg(test)]
mod fit_explore_epilogue_tests;
#[cfg(test)]
mod format_gap_marker_tests;
#[cfg(test)]
mod head_window_of_tests;
#[cfg(test)]
mod join_parts_with_named_gaps_tests;
#[cfg(test)]
mod number_source_lines_tests;
#[cfg(test)]
mod prove_emitted_ranges_tests;
#[cfg(test)]
mod render_source_range_tests;
#[cfg(test)]
mod rendered_span_cost_tests;
#[cfg(test)]
mod room_for_lines_tests;
#[cfg(test)]
mod shortest_unique_suffixes_tests;
#[cfg(test)]
mod source_helpers_tests;
#[cfg(test)]
mod source_line_cost_tests;
#[cfg(test)]
mod source_view_line_count_tests;
#[cfg(test)]
mod source_view_line_tests;
#[cfg(test)]
mod source_view_new_tests;
#[cfg(test)]
mod source_view_render_tests;
#[cfg(test)]
mod symbols_between_ranges_tests;
#[cfg(test)]
mod symbols_not_in_ranges_tests;
#[cfg(test)]
mod window_to_ceiling_tests;

pub use number_source_lines::number_source_lines;
