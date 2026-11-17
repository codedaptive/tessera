//! The passes C and C++ share: annotation macro calls, lone macro lines, leading attribute macros, Foundation enum
//! macros, CUDA constructs, and the directive-line restore every pipeline ends with. Objective-C runs two of them:
//! Foundation enum macros, and lone macro lines under its own `LoneMacroRules`.

mod blank_annotation_macro_calls;
mod blank_c_leading_attr_macros;
mod blank_cuda_constructs;
mod blank_lone_macro_lines;
mod first_code_char_after;
mod is_c_return_type_macro;
mod lone_macro_rules;
mod looks_like_cuda_source;
mod restore_directive_lines;
mod rewrite_foundation_enum_macros;
pub(crate) use blank_annotation_macro_calls::blank_annotation_macro_calls;
pub(crate) use blank_c_leading_attr_macros::blank_c_leading_attr_macros;
pub(crate) use blank_cuda_constructs::blank_cuda_constructs;
pub(crate) use blank_lone_macro_lines::blank_lone_macro_lines;
pub(crate) use first_code_char_after::first_code_char_after;
pub(crate) use is_c_return_type_macro::is_c_return_type_macro;
pub(crate) use lone_macro_rules::LoneMacroRules;
pub(crate) use looks_like_cuda_source::looks_like_cuda_source;
pub(crate) use restore_directive_lines::restore_directive_lines;
pub(crate) use rewrite_foundation_enum_macros::rewrite_foundation_enum_macros;
#[cfg(test)]
mod blank_annotation_macro_calls_tests;
#[cfg(test)]
mod blank_c_leading_attr_macros_tests;
#[cfg(test)]
mod blank_cuda_constructs_tests;
#[cfg(test)]
mod blank_lone_macro_lines_tests;
#[cfg(test)]
mod first_code_char_after_tests;
#[cfg(test)]
mod is_c_return_type_macro_tests;
#[cfg(test)]
mod lone_macro_rules_tests;
#[cfg(test)]
mod looks_like_cuda_source_tests;
#[cfg(test)]
mod restore_directive_lines_tests;
#[cfg(test)]
mod rewrite_foundation_enum_macros_tests;
