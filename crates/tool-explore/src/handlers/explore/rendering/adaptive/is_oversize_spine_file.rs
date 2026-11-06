//! An oversized spine file may collapse only when another uniquely named callable also needs room.
use super::{is_adaptive_callable, AdaptiveRoles, ExploreFileGroup, FileBudget, RenderContext};
use crate::explore::source::rendered_span_cost;
use crate::explore::source::SourceView;
pub(crate) fn is_oversize_spine_file(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    raw: &SourceView<'_>,
    budget: &FileBudget,
    roles: &AdaptiveRoles<'_>,
    has_spine: bool,
) -> bool {
    if !has_spine {
        return false;
    }
    let chars: usize = group
        .nodes
        .iter()
        .filter(|n| {
            is_adaptive_callable(n.kind)
                && (roles.spine.contains(n.id.as_str()) || ctx.flow.unique_ids.contains(&n.id))
        })
        .map(|n| rendered_span_cost(raw, n.start_line, n.end_line))
        .sum();
    if chars <= budget.allowance {
        return false;
    }
    group.nodes.iter().any(|n| {
        is_adaptive_callable(n.kind)
            && ctx.flow.unique_ids.contains(&n.id)
            && !roles.spine.contains(n.id.as_str())
    })
}
