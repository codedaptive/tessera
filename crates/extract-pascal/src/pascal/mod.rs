//! Pascal's grammar, configuration and hooks.

mod pascal_extractor;
mod pascal_grammar;
mod pascal_hooks;
mod pascal_language;
mod pascal_metadata;
#[cfg(test)]
mod chained_calls_fork_cases_tests;
#[cfg(test)]
mod delphi_syntax_fork_cases_tests;
#[cfg(test)]
mod extraction_fork_cases_tests;
#[cfg(test)]
mod for_in_var_fork_cases_tests;
#[cfg(test)]
mod fork_case_tests_support;
#[cfg(test)]
mod nested_routines_fork_cases_tests;
#[cfg(test)]
mod param_attributes_fork_cases_tests;
#[cfg(test)]
mod parenless_calls_fork_cases_tests;
#[cfg(test)]
mod reference_boundaries_fork_cases_tests;
#[cfg(test)]
mod system_calls_fork_cases_tests;
#[cfg(test)]
mod parse_comparison_tests;
#[cfg(test)]
mod pascal_extractor_tests;
#[cfg(test)]
mod pascal_grammar_tests;
#[cfg(test)]
mod pascal_hooks_tests;
#[cfg(test)]
mod pascal_language_tests;
#[cfg(test)]
mod pascal_metadata_tests;

pub use pascal_extractor::PascalExtractor;
pub use pascal_grammar::pascal_grammar;
