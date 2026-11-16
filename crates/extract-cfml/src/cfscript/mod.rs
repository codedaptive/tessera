//! CFScript mappings and hooks for the shared native tree-sitter walker (the fork's
//! `src/extraction/languages/cfscript.ts` and its cfscript branches of `tree-sitter.ts`).

mod cf_include_call_template;
mod cfscript_call;
mod cfscript_extractor;
mod cfscript_hooks;
mod cfscript_import;
mod cfscript_language;
mod cfscript_metadata;
mod component_inheritance;
mod constructed_component;
mod created_component;
mod is_cf_include_call;
mod is_component_path;
mod literal_string;
mod strip_quotes;
mod template_argument;
use cf_include_call_template::cf_include_call_template;
use cfscript_call::cfscript_call;
pub use cfscript_extractor::CfscriptExtractor;
use cfscript_import::cfscript_import;
use component_inheritance::component_inheritance;
use constructed_component::constructed_component;
use created_component::created_component;
use is_cf_include_call::is_cf_include_call;
use is_component_path::is_component_path;
use literal_string::literal_string;
use strip_quotes::strip_quotes;
use template_argument::template_argument;
#[cfg(test)]
mod cf_include_call_template_tests;
#[cfg(test)]
mod cfscript_call_tests;
#[cfg(test)]
mod cfscript_hooks_tests;
#[cfg(test)]
mod cfscript_import_tests;
#[cfg(test)]
mod cfscript_language_tests;
#[cfg(test)]
mod cfscript_metadata_tests;
#[cfg(test)]
mod component_inheritance_tests;
#[cfg(test)]
mod constructed_component_tests;
#[cfg(test)]
mod created_component_tests;
#[cfg(test)]
mod is_cf_include_call_tests;
#[cfg(test)]
mod is_component_path_tests;
#[cfg(test)]
mod literal_string_tests;
#[cfg(test)]
mod strip_quotes_tests;
#[cfg(test)]
mod template_argument_tests;
#[cfg(test)]
mod test_support;
