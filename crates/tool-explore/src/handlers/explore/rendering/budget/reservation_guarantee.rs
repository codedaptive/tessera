//! A named file's share above the safety valve is funded only from spare room, never promised twice.
use super::super::super::rank::ExploreFileGroup;
use super::ALLOCATION_POLICY;
use crate::tools::explore::diagnostics::ExploreOutputBudget;
pub(crate) fn reservation_guarantee(
    group: &ExploreFileGroup,
    reserved: usize,
    budget: ExploreOutputBudget,
) -> usize {
    if group.meta.named || group.meta.pinned {
        reserved
            .min((budget.max_output_chars as f64 * ALLOCATION_POLICY.max_share).round() as usize)
    } else {
        reserved
    }
}
