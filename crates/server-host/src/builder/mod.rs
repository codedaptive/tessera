//! server-host's modules from the server lane.

mod builder_on_demand;
mod builder_on_demand_new;
mod builder_on_demand_project_builder;
mod builder_slot;
mod project_builder;
mod project_ensure_outcome;
mod project_ensure_outcome_default;
mod project_ensure_outcome_from_sync;
mod unbuilt_directory;
pub use builder_on_demand::BuilderOnDemand;
pub use project_builder::ProjectBuilder;
pub use project_ensure_outcome::ProjectEnsureOutcome;
pub use unbuilt_directory::UnbuiltDirectory;
#[cfg(any(test, feature = "test-support"))]
pub mod test_builder;
#[cfg(any(test, feature = "test-support"))]
mod recording_builder_asked;
#[cfg(any(test, feature = "test-support"))]
mod recording_builder_project_builder;
#[cfg(test)]
mod builder_on_demand_new_tests;
#[cfg(test)]
mod builder_on_demand_project_builder_tests;
#[cfg(test)]
mod builder_on_demand_tests;
#[cfg(test)]
mod builder_slot_tests;
#[cfg(test)]
mod project_builder_tests;
#[cfg(test)]
mod project_ensure_outcome_default_tests;
#[cfg(test)]
mod project_ensure_outcome_from_sync_tests;
#[cfg(test)]
mod recording_builder_asked_tests;
#[cfg(test)]
mod recording_builder_project_builder_tests;
