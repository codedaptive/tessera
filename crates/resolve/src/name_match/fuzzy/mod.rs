//! The fuzzy last resort (fork `matchFuzzy`): one callable by the name alone, at low confidence.

mod match_fuzzy;

pub(crate) use match_fuzzy::match_fuzzy;

#[cfg(test)]
mod match_fuzzy_tests;
