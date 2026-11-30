//! The type a Go value has: a local's value, a call's result, a field, an element, read through the index.

mod go_asserted_local_type;
mod go_assertion_bindings;
mod go_builtin_call_type;
mod go_called_type;
mod go_chain_head_type;
mod go_declared_value_type;
mod go_element_of;
mod go_expr_type;
mod go_field_type_of;
mod go_func_field_result_type;
mod go_imported_chain_head_type;
mod go_local_value;
mod go_local_value_of;
mod go_method_on_element;
mod go_method_result_type;
mod go_node_lines;
mod go_package_value_type;
mod go_package_value_type_of;
mod go_package_var_spec_type;
mod go_package_var_type_text;
mod go_receiver_chain_type;
mod go_signature_result_type;
mod go_sliced_type;
mod go_struct_members;
mod go_struct_members_of;
mod go_struct_of;
mod go_type_args_link;
mod go_type_params_at;
mod go_type_spec;
mod go_type_spec_of;
mod go_type_text_at;
mod go_typed;
mod go_valued_has_no_project_methods;
mod go_value_depth;
mod is_go_array_text;
mod is_go_test_file;

pub(crate) use go_asserted_local_type::go_asserted_local_type;
use go_assertion_bindings::go_assertion_bindings;
use go_builtin_call_type::go_builtin_call_type;
pub(crate) use go_called_type::go_called_type;
use go_chain_head_type::go_chain_head_type;
pub(crate) use go_declared_value_type::go_declared_value_type;
pub(crate) use go_element_of::go_element_of;
pub(crate) use go_expr_type::go_expr_type;
pub(crate) use go_field_type_of::go_field_type_of;
pub(crate) use go_func_field_result_type::go_func_field_result_type;
use go_imported_chain_head_type::go_imported_chain_head_type;
pub(crate) use go_local_value::GoLocalValue;
pub(crate) use go_local_value_of::go_local_value_of;
pub(crate) use go_method_on_element::go_method_on_element;
pub(crate) use go_method_result_type::go_method_result_type;
use go_node_lines::go_node_lines;
use go_package_value_type::GoPackageValueType;
pub(crate) use go_package_value_type_of::go_package_value_type_of;
pub(crate) use go_package_var_spec_type::go_package_var_spec_type;
pub(crate) use go_package_var_type_text::go_package_var_type_text;
pub(crate) use go_receiver_chain_type::go_receiver_chain_type;
pub(crate) use go_signature_result_type::go_signature_result_type;
pub(crate) use go_sliced_type::go_sliced_type;
pub(crate) use go_struct_members::GoStructMembers;
pub(crate) use go_struct_members_of::go_struct_members_of;
pub(crate) use go_struct_of::go_struct_of;
pub(crate) use go_type_args_link::go_type_args_link;
pub(crate) use go_type_params_at::go_type_params_at;
pub(crate) use go_type_spec::GoTypeSpec;
pub(crate) use go_type_spec_of::go_type_spec_of;
pub(crate) use go_type_text_at::go_type_text_at;
pub(crate) use go_typed::GoTyped;
pub(crate) use go_valued_has_no_project_methods::go_valued_has_no_project_methods;
pub(crate) use go_value_depth::GO_VALUE_DEPTH;
use is_go_array_text::is_go_array_text;
use is_go_test_file::is_go_test_file;

#[cfg(test)]
mod go_asserted_local_type_tests;
#[cfg(test)]
mod go_declared_value_type_tests;
#[cfg(test)]
mod go_expr_type_tests;
#[cfg(test)]
mod go_value_fixture;
