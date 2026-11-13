//! Ranked source reservations and the cost of spending them.

use super::RenderContext;
use super::RenderLedger;
mod allocate_explore_budget;
pub(crate) use allocate_explore_budget::allocate_explore_budget;
#[cfg(test)]
mod allocate_explore_budget_tests;
mod allocation_policy;
pub(crate) use allocation_policy::ALLOCATION_POLICY;
mod explore_allocation_policy;
pub(crate) use explore_allocation_policy::ExploreAllocationPolicy;
mod explore_allocation_candidate;
pub(crate) use explore_allocation_candidate::ExploreAllocationCandidate;
mod explore_allocation;
pub(crate) use explore_allocation::ExploreAllocation;
mod explore_allocation_reserved;
#[cfg(test)]
mod explore_allocation_reserved_tests;
mod file_budget;
pub(crate) use file_budget::FileBudget;
mod file_render_budget;
pub(crate) use file_render_budget::file_render_budget;
#[cfg(test)]
mod file_render_budget_tests;
mod reservation_guarantee;
pub(crate) use reservation_guarantee::reservation_guarantee;
mod owed_file_reservations;
#[cfg(test)]
mod reservation_guarantee_tests;
pub(crate) use owed_file_reservations::owed_file_reservations;
#[cfg(test)]
mod owed_file_reservations_tests;
mod section_cost;
pub(crate) use section_cost::section_cost;
#[cfg(test)]
mod section_cost_tests;
mod overrun_header_limit;
pub(crate) use overrun_header_limit::overrun_header_limit;
#[cfg(test)]
mod overrun_header_limit_tests;
mod section_overhead;
pub(crate) use section_overhead::section_overhead;
#[cfg(test)]
mod section_overhead_tests;
