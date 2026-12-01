//! The fuzzy last resort (fork `matchFuzzy`): one callable by the name alone, at low confidence.

mod is_fuzzy_survivor;
mod match_fuzzy;
pub(crate) use match_fuzzy::match_fuzzy;
#[cfg(test)]
mod match_fuzzy_tests;
