//! The server's use of the index builder (docs/SPEC-codegraph-server-2026-10-30.md item 9): `ProjectBuilder`,
//! what an engine asks of it (ensure before a tool call, release when the open-project table lets a root go,
//! stop at shutdown), and `BuilderOnDemand`, the one a server process runs: sync's `BuilderClient`, started by
//! the first call that needs it. Private: where it stands (`BuilderSlot`).

mod builder_on_demand;
mod builder_on_demand_new;
mod builder_on_demand_project_builder;
mod builder_slot;
mod project_builder;

pub use builder_on_demand::BuilderOnDemand;
pub use project_builder::ProjectBuilder;

#[cfg(test)]
pub(crate) mod test_builder;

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
