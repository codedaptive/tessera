//! A Python file read at module scope, the fork's way: its lines with comments blanked, which lines start a
//! statement, which lines belong to a scope itself, and how a line binds a name.

mod blank_python_strings;
mod names_python_word;
mod python_assignment;
mod python_assignment_parts;
mod python_binding;
mod python_binds_locally;
mod python_code_bytes;
mod python_constructor_call;
mod python_global_bindings;
mod python_import_bindings;
mod python_import_keys;
mod python_line_bindings;
mod python_main_block_lines;
mod python_member_lines;
mod python_own_lines;
mod python_statement_starts;
pub(crate) use blank_python_strings::blank_python_strings;
pub(crate) use names_python_word::names_python_word;
pub(crate) use python_assignment::python_assignment;
pub(crate) use python_assignment_parts::PythonAssignmentParts;
pub(crate) use python_binding::PythonBinding;
pub(crate) use python_binds_locally::python_binds_locally;
pub(crate) use python_code_bytes::python_code_bytes;
pub(crate) use python_constructor_call::python_constructor_call;
pub(crate) use python_global_bindings::python_global_bindings;
pub(crate) use python_import_bindings::python_import_bindings;
pub(crate) use python_import_keys::python_import_keys;
pub(crate) use python_line_bindings::python_line_bindings;
pub(crate) use python_main_block_lines::python_main_block_lines;
pub(crate) use python_member_lines::python_member_lines;
pub(crate) use python_own_lines::python_own_lines;
pub(crate) use python_statement_starts::python_statement_starts;
#[cfg(test)]
mod blank_python_strings_tests;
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
mod python_global_bindings_tests;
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
mod python_own_lines_tests;
#[cfg(test)]
mod python_statement_starts_tests;
