//! Synthesized edges and the files synthesis read: replacing the whole synthesized set with its inputs in one
//! transaction, and the reads a sync's synthesis gate asks.

mod has_synthesized_edges_touching_file;
pub(super) mod is_synthesized;
mod replace_synthesized_edges;
mod synthesis_replace_report;
mod synthesized_edges;
mod was_synthesis_input;
pub use synthesis_replace_report::SynthesisReplaceReport;
#[cfg(test)]
mod has_synthesized_edges_touching_file_tests;
#[cfg(test)]
mod is_synthesized_tests;
#[cfg(test)]
mod replace_synthesized_edges_tests;
#[cfg(test)]
mod synthesized_edges_tests;
#[cfg(test)]
mod was_synthesis_input_tests;
