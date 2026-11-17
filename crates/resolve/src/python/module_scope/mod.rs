//! A Python file read at module scope, the fork's way: its lines with comments blanked, which lines start a
//! statement, which lines belong to a scope itself, and how a line binds a name; the classes a module global can
//! hold and the method a call through it reaches; and whether a receiver names a module from outside the project.

mod blank_python_strings;
mod external_writes;
mod global_target;
mod is_python_module_global;
mod is_python_outside_module_name;
mod is_python_outside_module_receiver;
mod is_python_project_module;
mod is_python_project_module_any_root;
mod names_python_word;
mod python_assignment;
mod python_assignment_parts;
mod python_binding;
mod python_binds_locally;
mod python_code_bytes;
mod python_constructor_call;
mod python_derives_from;
mod python_dynamic_global_write;
mod python_external_writes;
mod python_global_bindings;
mod python_global_classes;
mod python_global_members;
mod python_global_receiver_target;
mod python_global_write;
mod python_import_bindings;
mod python_import_keys;
mod python_line_bindings;
mod python_main_block_lines;
mod python_member_lines;
mod python_own_global_writes;
mod python_own_lines;
mod python_statement_starts;
mod python_statement_text;
pub(crate) use blank_python_strings::blank_python_strings;
pub(crate) use external_writes::ExternalWrites;
pub(crate) use global_target::GlobalTarget;
pub(crate) use is_python_module_global::is_python_module_global;
pub(crate) use is_python_outside_module_name::is_python_outside_module_name;
pub(crate) use is_python_outside_module_receiver::is_python_outside_module_receiver;
pub(crate) use is_python_project_module::is_python_project_module;
pub(crate) use is_python_project_module_any_root::is_python_project_module_any_root;
pub(crate) use names_python_word::names_python_word;
pub(crate) use python_assignment::python_assignment;
pub(crate) use python_assignment_parts::PythonAssignmentParts;
pub(crate) use python_binding::PythonBinding;
pub(crate) use python_binds_locally::python_binds_locally;
pub(crate) use python_code_bytes::python_code_bytes;
pub(crate) use python_constructor_call::python_constructor_call;
pub(crate) use python_derives_from::python_derives_from;
pub(crate) use python_dynamic_global_write::python_dynamic_global_write;
pub(crate) use python_external_writes::python_external_writes;
pub(crate) use python_global_bindings::python_global_bindings;
pub(crate) use python_global_classes::python_global_classes;
pub(crate) use python_global_members::python_global_members;
pub(crate) use python_global_receiver_target::python_global_receiver_target;
pub(crate) use python_global_write::PythonGlobalWrite;
pub(crate) use python_import_bindings::python_import_bindings;
pub(crate) use python_import_keys::python_import_keys;
pub(crate) use python_line_bindings::python_line_bindings;
pub(crate) use python_main_block_lines::python_main_block_lines;
pub(crate) use python_member_lines::python_member_lines;
pub(crate) use python_own_global_writes::python_own_global_writes;
pub(crate) use python_own_lines::python_own_lines;
pub(crate) use python_statement_starts::python_statement_starts;
pub(crate) use python_statement_text::python_statement_text;
#[cfg(test)]
mod blank_python_strings_tests;
#[cfg(test)]
mod is_python_module_global_tests;
#[cfg(test)]
mod is_python_outside_module_name_tests;
#[cfg(test)]
mod is_python_outside_module_receiver_tests;
#[cfg(test)]
mod is_python_project_module_any_root_tests;
#[cfg(test)]
mod is_python_project_module_tests;
#[cfg(test)]
mod names_python_word_tests;
#[cfg(test)]
mod python_assignment_tests;
#[cfg(test)]
mod python_binds_locally_tests;
#[cfg(test)]
mod python_code_bytes_tests;
#[cfg(test)]
mod python_constructor_call_tests;
#[cfg(test)]
mod python_derives_from_tests;
#[cfg(test)]
mod python_dynamic_global_write_tests;
#[cfg(test)]
mod python_external_writes_tests;
#[cfg(test)]
mod python_global_bindings_tests;
#[cfg(test)]
mod python_global_classes_tests;
#[cfg(test)]
mod python_global_members_tests;
#[cfg(test)]
mod python_global_receiver_target_tests;
#[cfg(test)]
mod python_import_bindings_tests;
#[cfg(test)]
mod python_import_keys_tests;
#[cfg(test)]
mod python_line_bindings_tests;
#[cfg(test)]
mod python_main_block_lines_tests;
#[cfg(test)]
mod python_member_lines_tests;
#[cfg(test)]
mod python_own_global_writes_tests;
#[cfg(test)]
mod python_own_lines_tests;
#[cfg(test)]
mod python_statement_starts_tests;
#[cfg(test)]
mod python_statement_text_tests;
