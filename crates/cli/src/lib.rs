//! cli's modules from the tools lane.

pub mod registry;

pub mod run;
pub use run::run;
#[cfg(test)]
mod run_tests;
