//! Cross-file Go method `contains` edges, the fork's first Go pre-pass (4fdda779, callback-synthesizer.ts:1484-1553,
//! run before SYNTH_PASSES at :5545-5563).

mod go_method_contains_edges;
#[cfg(test)]
mod go_method_contains_edges_tests;

pub use go_method_contains_edges::go_method_contains_edges;
