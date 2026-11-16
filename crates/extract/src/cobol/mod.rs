//! The COBOL extractor (the fork's `src/extraction/languages/cobol.ts`) on the shared native tree-sitter walker.

mod cobol_extractor;
mod cobol_language;
pub use cobol_extractor::CobolExtractor;
#[cfg(test)]
mod cobol_language_tests;
