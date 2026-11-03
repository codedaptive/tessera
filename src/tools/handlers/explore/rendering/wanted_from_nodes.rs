//! File and import bookkeeping are excluded except the named COBOL include entries the gather admitted.
use super::super::rank::ExploreFileGroup;
use super::RenderContext;
use crate::shared::NodeKind;
use crate::tools::explore::source::ExploreWantedSpan;
use std::collections::HashSet;
pub(crate) fn wanted_from_nodes(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
) -> Vec<ExploreWantedSpan> {
    let entries = ctx
        .gather
        .subgraph
        .roots
        .iter()
        .chain(&ctx.gather.named_ids)
        .cloned()
        .collect::<HashSet<_>>();
    group
        .nodes
        .iter()
        .filter(|n| !matches!(n.kind, NodeKind::File | NodeKind::Export) && n.start_line > 0)
        .map(|n| ExploreWantedSpan {
            name: n.name.clone(),
            kind: n.kind.to_string(),
            start: n.start_line,
            end: n.end_line,
            importance: if entries.contains(&n.id) {
                10.0
            } else if ctx
                .flow
                .named
                .iter()
                .chain(&ctx.flow.dynamic_named)
                .any(|m| m.id == n.id)
            {
                9.0
            } else {
                1.0
            },
            spine: ctx.flow.chain.iter().any(|s| s.node.id == n.id),
            qualified_name: Some(n.qualified_name.clone()),
        })
        .collect()
}
