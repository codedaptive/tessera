//! Query helpers shared by the tools that read the graph's questionable edges, the diff types blast and orphans
//! share, and `BlastNode`.

mod blast_node;
mod change_status;
mod change_status_as_str;
mod changed_file;
mod declared_instance_confidence;
mod hunk;
mod hunk_line;
mod hunk_shape;
pub mod is_candidate_edge;
mod line_range;
pub use blast_node::BlastNode;
pub use change_status::ChangeStatus;
pub use changed_file::ChangedFile;
pub use declared_instance_confidence::DECLARED_INSTANCE_CONFIDENCE;
pub use hunk::Hunk;
pub use hunk_line::HunkLine;
pub use hunk_shape::HunkShape;
pub use is_candidate_edge::is_candidate_edge;
pub use line_range::LineRange;
#[cfg(test)]
mod change_status_as_str_tests;
#[cfg(test)]
mod is_candidate_edge_tests;
