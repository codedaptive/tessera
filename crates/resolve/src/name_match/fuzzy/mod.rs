//! resolve's modules from the resolve lane.

mod match_fuzzy;
pub(crate) use match_fuzzy::match_fuzzy;
#[cfg(test)]
mod match_fuzzy_tests;
