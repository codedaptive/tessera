//! JavaScript's and JSX's walker mappings and hooks, from languages/javascript.ts at 4fdda779. The helpers
//! javascript.ts shares with typescript.ts live in the typescript module.

mod javascript_extractor;
mod javascript_hooks;
mod javascript_language;
mod javascript_metadata;

pub use javascript_extractor::JavaScriptExtractor;

#[cfg(test)]
mod javascript_extractor_tests;
#[cfg(test)]
mod javascript_hooks_tests;
#[cfg(test)]
mod javascript_language_tests;
#[cfg(test)]
mod javascript_metadata_tests;
