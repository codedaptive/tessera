//! The store synthesis entry point (fork 4fdda779, callback-synthesizer.ts:5471-5719).

use super::{
    synth_passes, synthesize_callback_edges, write_synthesized_edges, StoreSynthesisGraph,
};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreError};

/// Synthesize and persist edges, returning read errors before any write (4fdda779, callback-synthesizer.ts:5471-5719).
/// There is no production caller yet; the call site belongs in `crates/index/src/index/resolve_step.rs`.
pub fn synthesize_store(store: &Store, ctx: &StoreContext<'_>) -> Result<usize, StoreError> {
    synthesize_with(store, &StoreSynthesisGraph::new(store), ctx)
}

pub(super) fn synthesize_with(
    store: &Store,
    graph: &StoreSynthesisGraph<'_>,
    ctx: &StoreContext<'_>,
) -> Result<usize, StoreError> {
    let edges = synthesize_callback_edges(graph, ctx, synth_passes());
    if let Some(error) = graph.take_error().or_else(|| ctx.take_error()) {
        return Err(error);
    }
    write_synthesized_edges(store, &edges)
}
