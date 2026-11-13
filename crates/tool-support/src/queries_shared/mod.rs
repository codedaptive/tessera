//! Query helpers shared by the tools that read the graph's questionable edges; the diff source blast and orphans
//! are to share (`changed_files`, `ref_exists`, through the `vcs` seam) with its types and the hunk parser; the
//! blast walk's store queries (`BlastStore`, `IncomingEdge`, and `store_over`, building `BlastStoreOver` over the
//! index's read traits); `TEST_PATH`; and `BlastNode`.

mod apply_hunks;
mod blast_node;
mod blast_store;
mod blast_store_over;
mod blast_store_over_blast_store;
mod change_status;
mod change_status_as_str;
mod changed_file;
mod changed_files;
mod changed_set;
mod declared_instance_confidence;
mod hunk;
mod hunk_cursor;
mod hunk_line;
mod hunk_shape;
mod incoming_edge;
pub mod is_candidate_edge;
mod line_range;
mod read_hunk_line;
mod ref_exists;
mod store_over;
mod strip_prefix;
mod test_path;
mod unquote_c;
pub use apply_hunks::apply_hunks;
pub use blast_node::BlastNode;
pub use blast_store::BlastStore;
pub use blast_store_over::BlastStoreOver;
pub use change_status::ChangeStatus;
pub use changed_file::ChangedFile;
pub use changed_files::changed_files;
pub use changed_set::ChangedSet;
pub use declared_instance_confidence::DECLARED_INSTANCE_CONFIDENCE;
pub use hunk::Hunk;
pub use hunk_line::HunkLine;
pub use hunk_shape::HunkShape;
pub use incoming_edge::IncomingEdge;
pub use is_candidate_edge::is_candidate_edge;
pub use line_range::LineRange;
pub use ref_exists::ref_exists;
pub use store_over::store_over;
pub use test_path::TEST_PATH;
#[cfg(test)]
mod blast_store_over_blast_store_tests;
#[cfg(test)]
mod fake_store_reads_tests;
#[cfg(test)]
mod fake_vcs_tests;
#[cfg(test)]
mod changed_files_tests;
#[cfg(test)]
mod ref_exists_tests;
#[cfg(test)]
mod store_over_tests;
#[cfg(test)]
mod apply_hunks_tests;
#[cfg(test)]
mod change_status_as_str_tests;
#[cfg(test)]
mod is_candidate_edge_tests;
#[cfg(test)]
mod read_hunk_line_tests;
#[cfg(test)]
mod strip_prefix_tests;
#[cfg(test)]
mod test_path_tests;
#[cfg(test)]
mod unquote_c_tests;
