//! The Vue extractor: the fork's `VueExtractor` (`src/extraction/vue-extractor.ts`) with its Options API reader
//! (`options`) and its template call scan (`template`). Crate-internal: `extract_markup_file_with` is the caller.

mod add_options_members;
mod extract_vue;
mod kebab_to_pascal;
mod options;
mod template;
mod vue_tag_refs;
mod vue_template_call_refs;
pub(crate) use add_options_members::add_options_members;
pub(crate) use extract_vue::extract_vue;
pub(crate) use kebab_to_pascal::kebab_to_pascal;
pub(crate) use vue_tag_refs::vue_tag_refs;
pub(crate) use vue_template_call_refs::vue_template_call_refs;
#[cfg(test)]
mod add_options_members_tests;
#[cfg(test)]
mod extract_vue_tests;
#[cfg(test)]
mod kebab_to_pascal_tests;
#[cfg(test)]
mod vue_tag_refs_tests;
#[cfg(test)]
mod vue_template_call_refs_tests;
