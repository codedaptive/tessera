//! Gated, first-edge-wins synthesis merge (fork 4fdda779, callback-synthesizer.ts:5471-5719).

use std::collections::HashSet;

use super::{is_manual_mock_path, SynthPass, SynthesisGraph};
use crate::resolve::context::ResolutionContext;
use crate::shared::{is_test_path, Edge};

/// Run enabled passes in slice order, deduplicate endpoints and hide production-to-mock edges (4fdda779).
pub fn synthesize_callback_edges(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    passes: &[SynthPass],
) -> Vec<Edge> {
    let languages = graph.file_languages();
    let pass_edges: Vec<Vec<Edge>> = passes
        .iter()
        .filter(|pass| (pass.gate)(&languages))
        .map(|pass| (pass.run)(graph, ctx))
        .collect();
    let mock_nodes: HashSet<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|file| is_manual_mock_path(file))
        .flat_map(|file| ctx.get_nodes_in_file(&file))
        .map(|node| node.id)
        .collect();
    let mut seen = HashSet::new();
    pass_edges
        .into_iter()
        .flatten()
        .filter(|edge| seen.insert(format!("{}>{}", edge.source, edge.target)))
        .filter(|edge| {
            !mock_nodes.contains(&edge.target)
                || ctx
                    .get_node_by_id(&edge.source)
                    .is_none_or(|source| is_test_path(&source.file_path))
        })
        .collect()
}
