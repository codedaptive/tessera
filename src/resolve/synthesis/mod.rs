//! Callback-edge synthesis over the resolved graph (fork 4fdda779, callback-synthesizer.ts:1740-1921).
//! Only interface-impl is ported; the other synthesis passes belong to later requests.

mod enclosing_fn;
mod is_manual_mock_hidden_from;
mod is_manual_mock_path;
mod make_line_at;
mod max_callbacks_per_channel;
mod store_synthesis_graph;
mod store_synthesis_graph_keep;
mod store_synthesis_graph_new;
mod store_synthesis_graph_reads;
mod store_synthesis_graph_take_error;
mod synth_pass;
mod synth_passes;
mod synthesis_graph;
mod synthesize_callback_edges;
mod synthesize_store;
mod write_synthesized_edges;

pub mod interface;

pub use enclosing_fn::enclosing_fn;
pub use is_manual_mock_hidden_from::is_manual_mock_hidden_from;
pub use is_manual_mock_path::is_manual_mock_path;
pub use make_line_at::make_line_at;
pub use max_callbacks_per_channel::MAX_CALLBACKS_PER_CHANNEL;
pub use store_synthesis_graph::StoreSynthesisGraph;
pub use synth_pass::SynthPass;
pub use synth_passes::synth_passes;
pub use synthesis_graph::SynthesisGraph;
pub use synthesize_callback_edges::synthesize_callback_edges;
pub use synthesize_store::synthesize_store;
pub use write_synthesized_edges::write_synthesized_edges;

#[cfg(test)]
mod enclosing_fn_tests;
#[cfg(test)]
mod is_manual_mock_hidden_from_tests;
#[cfg(test)]
mod is_manual_mock_path_tests;
#[cfg(test)]
mod make_line_at_tests;
#[cfg(test)]
mod max_callbacks_per_channel_tests;
#[cfg(test)]
mod store_synthesis_graph_tests;
#[cfg(test)]
mod store_synthesis_graph_keep_tests;
#[cfg(test)]
mod store_synthesis_graph_new_tests;
#[cfg(test)]
mod store_synthesis_graph_reads_tests;
#[cfg(test)]
mod store_synthesis_graph_take_error_tests;
#[cfg(test)]
mod synth_pass_tests;
#[cfg(test)]
mod synth_passes_tests;
#[cfg(test)]
mod synthesis_graph_tests;
#[cfg(test)]
mod synthesize_callback_edges_tests;
#[cfg(test)]
mod synthesize_store_tests;
#[cfg(test)]
mod write_synthesized_edges_tests;
