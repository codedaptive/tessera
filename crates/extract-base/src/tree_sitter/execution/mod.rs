//! Executable code: the body visitor, call and receiver naming, constructions, member reads, bound function names,
//! Rust impls and route macros (f2b04c92 tree-sitter.ts:442-760, 5283-6845, 7219-7745, 8201-8276).

mod body_structure_kind;
#[cfg(test)]
mod body_structure_kind_tests;
mod call_result_name;
#[cfg(test)]
mod call_result_name_tests;
mod commonjs_export_name;
#[cfg(test)]
mod commonjs_export_name_tests;
mod cpp_operator_call_name;
#[cfg(test)]
mod cpp_operator_call_name_tests;
mod cpp_stack_constructions;
#[cfg(test)]
mod cpp_stack_constructions_tests;
mod curried_wrapper_bound_name;
#[cfg(test)]
mod curried_wrapper_bound_name_tests;
mod dart_misparsed_generic_call;
#[cfg(test)]
mod dart_misparsed_generic_call_tests;
mod dart_prev_named;
#[cfg(test)]
mod dart_prev_named_tests;
mod dart_receiver_of;
#[cfg(test)]
mod dart_receiver_of_tests;
mod declarator_bound_function;
#[cfg(test)]
mod declarator_bound_function_tests;
mod emit_php_use_refs;
#[cfg(test)]
mod emit_php_use_refs_tests;
mod emit_py_from_import_refs;
#[cfg(test)]
mod emit_py_from_import_refs_tests;
mod emit_re_export_refs;
#[cfg(test)]
mod emit_re_export_refs_tests;
mod emit_ruby_require_refs;
#[cfg(test)]
mod emit_ruby_require_refs_tests;
mod emit_rust_use_binding_refs;
#[cfg(test)]
mod emit_rust_use_binding_refs_tests;
mod extends_clause_links;
#[cfg(test)]
mod extends_clause_links_tests;
mod extract_body_callable;
#[cfg(test)]
mod extract_body_callable_tests;
mod extract_body_calls;
#[cfg(test)]
mod extract_body_calls_tests;
mod extract_cpp_stack_construction;
#[cfg(test)]
mod extract_cpp_stack_construction_tests;
mod extract_dart_body_type_ref;
#[cfg(test)]
mod extract_dart_body_type_ref_tests;
mod extract_hooked_import;
#[cfg(test)]
mod extract_hooked_import_tests;
mod extract_inline_imports;
#[cfg(test)]
mod extract_inline_imports_tests;
mod extract_kotlin_infix_call;
#[cfg(test)]
mod extract_kotlin_infix_call_tests;
mod extract_ruby_call;
#[cfg(test)]
mod extract_ruby_call_tests;
mod extract_rust_impl_item;
#[cfg(test)]
mod extract_rust_impl_item_tests;
mod extract_rust_route_macro;
#[cfg(test)]
mod extract_rust_route_macro_tests;
mod extract_static_member_ref;
#[cfg(test)]
mod extract_static_member_ref_tests;
mod function_call_name;
#[cfg(test)]
mod function_call_name_tests;
mod go_embedded_type_name;
#[cfg(test)]
mod go_embedded_type_name_tests;
mod import_source;
#[cfg(test)]
mod import_source_tests;
mod inheritance_links;
#[cfg(test)]
mod inheritance_links_tests;
mod is_dart_type_name;
#[cfg(test)]
mod is_dart_type_name_tests;
mod is_js_member_chain;
#[cfg(test)]
mod is_js_member_chain_tests;
mod is_literal_receiver;
#[cfg(test)]
mod is_literal_receiver_tests;
mod is_unresolved_ts_js_chain;
#[cfg(test)]
mod is_unresolved_ts_js_chain_tests;
mod is_word_name;
#[cfg(test)]
mod is_word_name_tests;
mod keeps_bare_ts_js_receiver;
#[cfg(test)]
mod keeps_bare_ts_js_receiver_tests;
mod member_call_name;
#[cfg(test)]
mod member_call_name_tests;
mod method_invocation_name;
#[cfg(test)]
mod method_invocation_name_tests;
mod normalize_call_name;
#[cfg(test)]
mod normalize_call_name_tests;
mod peel_swift_call_wrappers;
#[cfg(test)]
mod peel_swift_call_wrappers_tests;
mod peel_ts_js_receiver;
#[cfg(test)]
mod peel_ts_js_receiver_tests;
mod peel_ts_prefixed_callee;
#[cfg(test)]
mod peel_ts_prefixed_callee_tests;
mod push_php_use_ref;
#[cfg(test)]
mod push_php_use_ref_tests;
mod quoted_identifier;
#[cfg(test)]
mod quoted_identifier_tests;
mod react_hook_bound_name;
#[cfg(test)]
mod react_hook_bound_name_tests;
mod receiver_call_name;
#[cfg(test)]
mod receiver_call_name_tests;
mod record_cpp_fn_ptr_binding;
#[cfg(test)]
mod record_cpp_fn_ptr_binding_tests;
mod find_type_in_scope;
mod rust_file_module_path;
mod rust_scope_binding;
mod rust_type_binding;
mod rust_type_path;
mod rust_use_binding;
mod rust_impl_type_name;
#[cfg(test)]
mod rust_impl_type_name_tests;
mod rust_receiver_chain;
#[cfg(test)]
mod rust_receiver_chain_tests;
mod rust_receiver_chain_max_links;
mod scala_base_type_name;
#[cfg(test)]
mod scala_base_type_name_tests;
mod strip_rust_turbofish;
#[cfg(test)]
mod strip_rust_turbofish_tests;
mod strip_vb_type_args;
#[cfg(test)]
mod strip_vb_type_args_tests;
mod supertype_name;
#[cfg(test)]
mod supertype_name_tests;
mod swift_unwrapped_text;
#[cfg(test)]
mod swift_unwrapped_text_tests;
mod swift_wrapped_operand;
#[cfg(test)]
mod swift_wrapped_operand_tests;
mod ts_js_callee_name;
#[cfg(test)]
mod ts_js_callee_name_tests;
mod ts_js_receiver_name;
#[cfg(test)]
mod ts_js_receiver_name_tests;
mod ts_this_subscript_receiver;
#[cfg(test)]
mod ts_this_subscript_receiver_tests;
mod vbnet_supertype_links;
#[cfg(test)]
mod vbnet_supertype_links_tests;
mod visit_body_node;
#[cfg(test)]
mod visit_body_node_tests;
pub(crate) use crate::cppmacro::strip_cpp_template_args;
pub(crate) use call_result_name::call_result_name;
pub(crate) use commonjs_export_name::commonjs_export_name;
pub(crate) use cpp_operator_call_name::cpp_operator_call_name;
pub(crate) use cpp_stack_constructions::cpp_stack_constructions;
pub(crate) use curried_wrapper_bound_name::curried_wrapper_bound_name;
pub(crate) use dart_misparsed_generic_call::dart_misparsed_generic_call;
pub(crate) use dart_prev_named::dart_prev_named;
pub(crate) use dart_receiver_of::dart_receiver_of;
pub(crate) use declarator_bound_function::declarator_bound_function;
pub(crate) use extends_clause_links::extends_clause_links;
pub(crate) use function_call_name::function_call_name;
pub(crate) use go_embedded_type_name::go_embedded_type_name;
pub(crate) use inheritance_links::inheritance_links;
pub(crate) use is_dart_type_name::is_dart_type_name;
pub(crate) use is_js_member_chain::is_js_member_chain;
pub(crate) use is_literal_receiver::is_literal_receiver;
pub(crate) use is_unresolved_ts_js_chain::is_unresolved_ts_js_chain;
pub use is_word_name::is_word_name;
pub(crate) use keeps_bare_ts_js_receiver::keeps_bare_ts_js_receiver;
pub(crate) use member_call_name::member_call_name;
pub(crate) use method_invocation_name::method_invocation_name;
pub(crate) use normalize_call_name::normalize_call_name;
pub(crate) use peel_swift_call_wrappers::peel_swift_call_wrappers;
pub(crate) use peel_ts_js_receiver::peel_ts_js_receiver;
pub(crate) use peel_ts_prefixed_callee::peel_ts_prefixed_callee;
pub(crate) use quoted_identifier::quoted_identifier;
pub(crate) use react_hook_bound_name::react_hook_bound_name;
pub(crate) use receiver_call_name::receiver_call_name;
pub(crate) use rust_impl_type_name::rust_impl_type_name;
pub(crate) use rust_receiver_chain::rust_receiver_chain;
pub use rust_receiver_chain_max_links::RUST_RECEIVER_CHAIN_MAX_LINKS;
pub(crate) use scala_base_type_name::scala_base_type_name;
pub(crate) use strip_rust_turbofish::strip_rust_turbofish;
pub use strip_vb_type_args::strip_vb_type_args;
pub(crate) use supertype_name::supertype_name;
pub(crate) use swift_unwrapped_text::swift_unwrapped_text;
pub(crate) use swift_wrapped_operand::swift_wrapped_operand;
pub(crate) use ts_js_callee_name::ts_js_callee_name;
pub(crate) use ts_js_receiver_name::ts_js_receiver_name;
pub(crate) use ts_this_subscript_receiver::ts_this_subscript_receiver;
pub(crate) use vbnet_supertype_links::vbnet_supertype_links;
#[cfg(test)]
mod find_type_in_scope_tests;
#[cfg(test)]
mod rust_file_module_path_tests;
#[cfg(test)]
mod rust_scope_binding_tests;
#[cfg(test)]
mod rust_type_binding_tests;
#[cfg(test)]
mod rust_type_path_tests;
#[cfg(test)]
mod rust_use_binding_tests;
