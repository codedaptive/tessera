//! Native variable declarations and function-bearing object owners.

mod extract_assigned_object_owner;
mod extract_assignment_variable;
mod extract_c_variables;
mod extract_generic_variable;
mod extract_go_variables;
mod extract_js_initializer_paths;
mod extract_js_variables;
mod extract_lua_function_value;
mod extract_lua_table_functions;
mod extract_lua_variables;
mod extract_object_literal_functions;
mod extract_pinia_setup_body;
mod extract_rtk_endpoints;
mod extract_rtk_hook_bindings;
mod extract_store_collection_methods;
mod extract_swift_variable;
mod find_initializer_returned_object;
mod find_pinia_setup_fn;
mod find_rtk_endpoints_object;
mod find_vue_store_collection_objects;
mod function_returned_object;
mod is_exported_later;
mod looks_like_vue_store_file;
mod lua_assignment_target;
mod lua_static_field_name;
mod object_has_inline_functions;
mod object_owner_path;
mod rtk_endpoint_handler;
mod rust_item_owner;
mod store_callee_name;
mod store_collection_objects;

pub(crate) use lua_assignment_target::lua_assignment_target;
pub(crate) use lua_static_field_name::lua_static_field_name;

#[cfg(test)]
mod extract_assigned_object_owner_tests;
#[cfg(test)]
mod extract_assignment_variable_tests;
#[cfg(test)]
mod extract_c_variables_tests;
#[cfg(test)]
mod extract_generic_variable_tests;
#[cfg(test)]
mod extract_go_variables_tests;
#[cfg(test)]
mod extract_js_initializer_paths_tests;
#[cfg(test)]
mod extract_js_variables_tests;
#[cfg(test)]
mod extract_lua_function_value_tests;
#[cfg(test)]
mod extract_lua_table_functions_tests;
#[cfg(test)]
mod extract_lua_variables_tests;
#[cfg(test)]
mod extract_object_literal_functions_tests;
#[cfg(test)]
mod extract_pinia_setup_body_tests;
#[cfg(test)]
mod extract_rtk_endpoints_tests;
#[cfg(test)]
mod extract_rtk_hook_bindings_tests;
#[cfg(test)]
mod extract_store_collection_methods_tests;
#[cfg(test)]
mod extract_swift_variable_tests;
#[cfg(test)]
mod is_exported_later_tests;
#[cfg(test)]
mod looks_like_vue_store_file_tests;
#[cfg(test)]
mod rust_item_owner_tests;
#[cfg(test)]
mod find_initializer_returned_object_tests;
#[cfg(test)]
mod find_pinia_setup_fn_tests;
#[cfg(test)]
mod find_rtk_endpoints_object_tests;
#[cfg(test)]
mod find_vue_store_collection_objects_tests;
#[cfg(test)]
mod function_returned_object_tests;
#[cfg(test)]
mod lua_assignment_target_tests;
#[cfg(test)]
mod lua_static_field_name_tests;
#[cfg(test)]
mod object_has_inline_functions_tests;
#[cfg(test)]
mod object_owner_path_tests;
#[cfg(test)]
mod rtk_endpoint_handler_tests;
#[cfg(test)]
mod store_callee_name_tests;
#[cfg(test)]
mod store_collection_objects_tests;
