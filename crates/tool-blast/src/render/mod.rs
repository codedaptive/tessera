//! Renderers for a blast report: terminal text, a PR-comment markdown body, and JSON.

mod area_json;
mod caveat_lines;
mod changed_file_json;
mod depth_label;
mod detail_sections;
mod headline;
mod impact_table;
mod impacted_json;
mod json_report;
mod markdown_report;
mod module_json;
mod node_json;
mod outside_focus_heading;
mod plural;
mod symbol_list;
mod test_glyph;
mod test_headline;
mod test_signal_section;
mod test_suite_section;
mod text_modules;
mod text_report;
pub use json_report::json_report;
pub use markdown_report::markdown_report;
pub use text_report::text_report;
#[cfg(test)]
mod area_json_tests;
#[cfg(test)]
mod caveat_lines_tests;
#[cfg(test)]
mod changed_file_json_tests;
#[cfg(test)]
mod depth_label_tests;
#[cfg(test)]
mod detail_sections_tests;
#[cfg(test)]
mod headline_tests;
#[cfg(test)]
mod impact_table_tests;
#[cfg(test)]
mod impacted_json_tests;
#[cfg(test)]
mod json_report_tests;
#[cfg(test)]
mod markdown_report_tests;
#[cfg(test)]
mod module_json_tests;
#[cfg(test)]
mod node_json_tests;
#[cfg(test)]
mod outside_focus_heading_tests;
#[cfg(test)]
mod plural_tests;
#[cfg(test)]
mod symbol_list_tests;
#[cfg(test)]
mod test_glyph_tests;
#[cfg(test)]
mod test_headline_tests;
#[cfg(test)]
mod test_signal_section_tests;
#[cfg(test)]
mod test_suite_section_tests;
#[cfg(test)]
mod text_modules_tests;
#[cfg(test)]
mod text_report_tests;
