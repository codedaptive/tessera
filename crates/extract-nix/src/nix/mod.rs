//! Nix binding, function, inherit and apply hooks for the shared native tree-sitter walker
//! (fork 4fdda779 src/extraction/languages/nix.ts).

mod callee_name;
mod curried_params_and_body;
mod direct_callee_name;
mod emit_apply_call;
mod emit_file_import;
mod emit_module_list_imports;
mod first_apply_argument;
mod format_function_signature;
mod handle_apply_expression;
mod handle_binding;
mod handle_function_expression;
mod handle_inherit;
mod inherited_attrs;
mod is_call_package_name;
mod is_returned_attrset_member;
mod is_static_project_path;
mod js_trimmed;
mod nix_extractor;
mod nix_hooks;
mod nix_language;
mod static_import_path;
mod unwrap_variable_expression;
mod utf16_prefix;
use callee_name::callee_name;
use curried_params_and_body::curried_params_and_body;
use direct_callee_name::direct_callee_name;
use emit_apply_call::emit_apply_call;
use emit_file_import::emit_file_import;
use emit_module_list_imports::emit_module_list_imports;
use first_apply_argument::first_apply_argument;
use format_function_signature::format_function_signature;
use handle_apply_expression::handle_apply_expression;
use handle_binding::handle_binding;
use handle_function_expression::handle_function_expression;
use handle_inherit::handle_inherit;
use inherited_attrs::inherited_attrs;
use is_call_package_name::is_call_package_name;
use is_returned_attrset_member::is_returned_attrset_member;
use is_static_project_path::is_static_project_path;
use js_trimmed::js_trimmed;
pub use nix_extractor::NixExtractor;
use static_import_path::static_import_path;
use unwrap_variable_expression::unwrap_variable_expression;
use utf16_prefix::utf16_prefix;
#[cfg(test)]
mod callee_name_tests;
#[cfg(test)]
mod curried_params_and_body_tests;
#[cfg(test)]
mod direct_callee_name_tests;
#[cfg(test)]
mod emit_apply_call_tests;
#[cfg(test)]
mod emit_file_import_tests;
#[cfg(test)]
mod emit_module_list_imports_tests;
#[cfg(test)]
mod first_apply_argument_tests;
#[cfg(test)]
mod format_function_signature_tests;
#[cfg(test)]
mod handle_apply_expression_tests;
#[cfg(test)]
mod handle_binding_tests;
#[cfg(test)]
mod handle_function_expression_tests;
#[cfg(test)]
mod handle_inherit_tests;
#[cfg(test)]
mod inherited_attrs_tests;
#[cfg(test)]
mod is_call_package_name_tests;
#[cfg(test)]
mod is_returned_attrset_member_tests;
#[cfg(test)]
mod is_static_project_path_tests;
#[cfg(test)]
mod js_trimmed_tests;
#[cfg(test)]
mod nix_hooks_tests;
#[cfg(test)]
mod nix_language_tests;
#[cfg(test)]
mod static_import_path_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod unwrap_variable_expression_tests;
#[cfg(test)]
mod utf16_prefix_tests;
