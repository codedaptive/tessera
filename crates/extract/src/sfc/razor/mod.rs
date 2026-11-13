//! The Razor and Blazor extractor: the fork's `RazorExtractor` (`src/extraction/razor-extractor.ts`).
//! Crate-internal: `extract_markup_file_with` is the caller.

mod blazor_builtin_components;
mod extract_razor;
mod last_segment;
mod match_brace;
mod razor_block_refs;
mod razor_code_blocks;
mod razor_directive_refs;
mod razor_script_refs;
#[cfg(test)]
mod razor_script_refs_tests;
mod razor_tag_refs;
mod script;
mod type_names;
pub(crate) use blazor_builtin_components::BLAZOR_BUILTIN_COMPONENTS;
pub(crate) use extract_razor::extract_razor;
pub(crate) use last_segment::last_segment;
pub(crate) use match_brace::match_brace;
pub(crate) use razor_block_refs::razor_block_refs;
pub(crate) use razor_code_blocks::razor_code_blocks;
pub(crate) use razor_directive_refs::razor_directive_refs;
pub(crate) use razor_script_refs::razor_script_refs;
pub(crate) use razor_tag_refs::razor_tag_refs;
pub(crate) use type_names::type_names;
#[cfg(test)]
mod blazor_builtin_components_tests;
#[cfg(test)]
mod extract_razor_tests;
#[cfg(test)]
mod last_segment_tests;
#[cfg(test)]
mod match_brace_tests;
#[cfg(test)]
mod razor_block_refs_tests;
#[cfg(test)]
mod razor_code_blocks_tests;
#[cfg(test)]
mod razor_directive_refs_tests;
#[cfg(test)]
mod razor_tag_refs_tests;
#[cfg(test)]
mod type_names_tests;
