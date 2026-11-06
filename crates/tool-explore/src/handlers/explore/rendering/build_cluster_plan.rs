//! Snapshot and focus preparation for the clustered source path.
use super::super::rank::ExploreFileGroup;
use super::{
    body_focus_lines, cluster_ranges, plan_file_ranges, ClusterPlan, RenderContext,
    EXACT_IMPORTANCE,
};
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourceView;
use ::graph::graph::reader::GraphReader;
pub(crate) fn build_cluster_plan<'a>(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    content: &'a str,
    served: Vec<ExploreLineRange>,
) -> ClusterPlan<'a> {
    let view = SourceView::new(content, ctx.numbered);
    let raw_view = SourceView::new(content, false);
    let ranges = plan_file_ranges(ctx, group, &view);
    let gap = ctx.budget.gap_threshold as u32;
    let exact = ranges
        .iter()
        .filter(|r| r.importance >= EXACT_IMPORTANCE)
        .collect::<Vec<_>>();
    let oversize = ranges
        .iter()
        .filter(|r| {
            r.spine
                && r.end - r.start + 1 > 200
                && r.spine_call_line
                    .is_some_and(|line| line >= r.start && line <= r.end)
                && !exact.iter().any(|x| x.start <= r.end && x.end >= r.start)
        })
        .cloned()
        .collect::<Vec<_>>();
    let mut exact_focus = Vec::new();
    for id in &ctx.gather.exact_ids {
        if let Some(n) = ctx.project.graph().node_by_id(id) {
            if n.file_path == group.path {
                exact_focus.push((
                    ExploreLineRange {
                        start: n.start_line,
                        end: n.end_line,
                    },
                    body_focus_lines(ctx, &n),
                ));
            }
        }
    }
    let clusters = cluster_ranges(&ranges, gap);
    ClusterPlan {
        path: group.path.clone(),
        view,
        raw_view,
        ranges,
        clusters,
        oversize,
        gap,
        served,
        pinned: ctx.gather.pinned.contains(&group.path),
        exact_focus,
    }
}
