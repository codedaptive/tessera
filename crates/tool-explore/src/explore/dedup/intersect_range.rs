//! Intersection with previously emitted spans.
use super::merge_ranges;
use crate::tools::explore::session::ExploreLineRange;
pub fn intersect_range(
    range: ExploreLineRange,
    served: &[ExploreLineRange],
) -> Vec<ExploreLineRange> {
    merge_ranges(
        &served
            .iter()
            .filter_map(|s| {
                let r = ExploreLineRange {
                    start: range.start.max(s.start),
                    end: range.end.min(s.end),
                };
                (r.start <= r.end).then_some(r)
            })
            .collect::<Vec<_>>(),
    )
}
