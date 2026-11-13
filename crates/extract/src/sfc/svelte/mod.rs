//! The Svelte extractor: the fork's `SvelteExtractor` (`src/extraction/svelte-extractor.ts`). Crate-internal:
//! `extract_markup_file_with` is the caller.

mod extract_svelte;
mod is_module_script;
mod svelte_runes;
mod svelte_template_calls;
pub(crate) use extract_svelte::extract_svelte;
pub(crate) use is_module_script::is_module_script;
pub(crate) use svelte_runes::SVELTE_RUNES;
pub(crate) use svelte_template_calls::svelte_template_calls;
#[cfg(test)]
mod extract_svelte_tests;
#[cfg(test)]
mod is_module_script_tests;
#[cfg(test)]
mod svelte_runes_tests;
#[cfg(test)]
mod svelte_template_calls_tests;
