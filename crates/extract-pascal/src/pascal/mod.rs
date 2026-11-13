//! Pascal's grammar, configuration and hooks.

mod pascal_extractor;
mod pascal_grammar;
mod pascal_hooks;
mod pascal_language;
mod pascal_metadata;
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
