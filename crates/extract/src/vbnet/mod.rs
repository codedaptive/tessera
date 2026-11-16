//! The VB.NET extractor (the fork's `src/extraction/languages/vbnet.ts`) on the shared native tree-sitter walker.

mod vbnet_extractor;
mod vbnet_language;
pub use vbnet_extractor::VbnetExtractor;
#[cfg(test)]
mod vbnet_language_tests;
