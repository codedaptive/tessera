//! Query helpers shared by the tools that read the graph's questionable edges, the diff types blast and orphans
//! are to share with the parsers that fill them from git's output, `TEST_PATH`, and `BlastNode`.

mod apply_hunks;
mod blast_node;
mod change_status;
mod change_status_as_str;
mod changed_file;
mod declared_instance_confidence;
mod hunk;
mod hunk_cursor;
mod hunk_line;
mod hunk_shape;
pub mod is_candidate_edge;
mod is_js_space;
mod line_range;
mod parse_name_status;
mod read_hunk_line;
mod strip_prefix;
mod test_path;
mod unquote_c;
pub use apply_hunks::apply_hunks;
pub use blast_node::BlastNode;
pub use change_status::ChangeStatus;
pub use changed_file::ChangedFile;
pub use declared_instance_confidence::DECLARED_INSTANCE_CONFIDENCE;
pub use hunk::Hunk;
pub use hunk_line::HunkLine;
pub use hunk_shape::HunkShape;
pub use is_candidate_edge::is_candidate_edge;
pub use is_js_space::is_js_space;
pub use line_range::LineRange;
pub use parse_name_status::parse_name_status;
pub use test_path::TEST_PATH;
#[cfg(test)]
mod apply_hunks_tests;
#[cfg(test)]
mod change_status_as_str_tests;
#[cfg(test)]
mod is_candidate_edge_tests;
#[cfg(test)]
mod is_js_space_tests;
#[cfg(test)]
mod parse_name_status_tests;
#[cfg(test)]
mod read_hunk_line_tests;
#[cfg(test)]
mod strip_prefix_tests;
#[cfg(test)]
mod test_path_tests;
#[cfg(test)]
mod unquote_c_tests;
