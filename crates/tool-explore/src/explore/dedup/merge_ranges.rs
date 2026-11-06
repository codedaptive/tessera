//! Unbounded coalescing for range algebra, not retained history.
use crate::explore::session::coalesce_ranges;
use crate::explore::session::ExploreLineRange;
pub fn merge_ranges(ranges: &[ExploreLineRange]) -> Vec<ExploreLineRange> {
    coalesce_ranges(ranges, usize::MAX).0
}
