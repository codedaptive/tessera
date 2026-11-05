//! Swift's error-recovering language extractor, matching languages/swift.ts at 4fdda779.

mod extract_swift_return_type;
mod join_swift_composition_continuations;
mod swift_extractor;
mod swift_hooks;
mod swift_language;
mod swift_metadata;

pub(crate) use swift_extractor::SwiftExtractor;

#[cfg(test)]
mod swift_extractor_tests;
#[cfg(test)]
mod join_swift_composition_continuations_tests;
#[cfg(test)]
mod extract_swift_return_type_tests;
#[cfg(test)]
mod swift_hooks_tests;
#[cfg(test)]
mod swift_language_tests;
#[cfg(test)]
mod swift_metadata_tests;
