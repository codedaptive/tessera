//! `codegraph_orphans`: its definition and its call's inputs.

mod orphans_args;
mod orphans_definition;
mod read_orphans_args;
pub use orphans_args::OrphansArgs;
pub use orphans_definition::orphans_definition;
pub use read_orphans_args::read_orphans_args;
#[cfg(test)]
mod orphans_definition_tests;
#[cfg(test)]
mod read_orphans_args_tests;
