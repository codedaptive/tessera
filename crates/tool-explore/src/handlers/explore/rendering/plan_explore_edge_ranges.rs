use super::super::gather::is_c_member_type_edge;
use super::super::rank::ExploreFileGroup;
use super::{ExploreRange, RenderContext};
use crate::explore::source::SourceView;
use ::graph::graph::reader::GraphReader;
use std::collections::HashSet;

pub(crate) fn plan_explore_edge_ranges(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    view: &SourceView<'_>,
) -> Vec<ExploreRange> {
    let mut ranges = Vec::new();
    let mut edge_lines = HashSet::new();
    for n in &group.nodes {
        for e in ctx.project.graph().outgoing_edges(&n.id, &[]) {
            let Some(line) = e.line.filter(|&line| line > 0 && line <= view.line_count()) else {
                continue;
            };
            if e.kind == ::shared::EdgeKind::Contains
                || is_c_member_type_edge(n, e.kind)
                || !edge_lines.insert((line, e.target.clone()))
            {
                continue;
            }
            ranges.push(ExploreRange {
                start: line,
                end: line,
                name: ctx
                    .gather
                    .subgraph
                    .get(&e.target)
                    .map_or_else(|| e.kind.to_string(), |n| n.name.clone()),
                kind: e.kind.to_string(),
                importance: 2.0,
                spine: false,
                spine_call_line: None,
                qualified_name: None,
                named: false,
                definition: false,
            });
        }
    }
    ranges
}
