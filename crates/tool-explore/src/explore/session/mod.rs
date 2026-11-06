//! Caller-owned bounded session-history algorithms; the production explore handler does not read or record this state.

mod explore_line_range;
pub use explore_line_range::ExploreLineRange;
mod explore_file_emission;
pub use explore_file_emission::ExploreFileEmission;
mod explore_emission;
pub use explore_emission::ExploreEmission;
mod explore_call_record;
pub use explore_call_record::ExploreCallRecord;
mod explore_project_state;
pub use explore_project_state::ExploreProjectState;
mod explore_session_view;
pub use explore_session_view::ExploreSessionView;
mod explore_session_limits;
pub use explore_session_limits::EXPLORE_SESSION_LIMITS;
mod explore_session_state;
pub use explore_session_state::ExploreSessionState;
mod explore_project_key;
pub use explore_project_key::explore_project_key;
mod coalesce_ranges;
pub use coalesce_ranges::coalesce_ranges;
mod ranges_cover;
pub use ranges_cover::ranges_cover;
mod explore_session_state_call_count;
mod explore_session_state_clear;
mod explore_session_state_for_project;
mod explore_session_state_record;
mod explore_session_state_snapshot;
mod explore_session_state_view;
mod view_for_project;
pub use view_for_project::view_for_project;
#[cfg(test)]
mod coalesce_ranges_tests;
#[cfg(test)]
mod explore_project_key_tests;
#[cfg(test)]
mod explore_session_state_call_count_tests;
#[cfg(test)]
mod explore_session_state_clear_tests;
#[cfg(test)]
mod explore_session_state_for_project_tests;
#[cfg(test)]
mod explore_session_state_record_tests;
#[cfg(test)]
mod explore_session_state_snapshot_tests;
#[cfg(test)]
mod explore_session_state_tests;
#[cfg(test)]
mod explore_session_state_view_tests;
#[cfg(test)]
mod ranges_cover_tests;
#[cfg(test)]
mod view_for_project_tests;
