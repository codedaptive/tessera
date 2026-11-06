//! tool-grep's modules from the tools lane.

mod format_grep_header;
mod format_grep_result;
mod grep_result_json;
mod zero_hit_note;
pub use format_grep_header::format_grep_header;
pub use format_grep_result::format_grep_result;
pub use grep_result_json::grep_result_json;
pub use zero_hit_note::zero_hit_note;
#[cfg(test)]
mod format_grep_header_tests;
#[cfg(test)]
mod format_grep_result_tests;
#[cfg(test)]
mod grep_result_json_tests;
#[cfg(test)]
mod zero_hit_note_tests;
