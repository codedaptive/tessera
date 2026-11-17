//! Text scanning for the attribute-type reader: Python strings, brackets, expressions and statements, the fork's way.

mod python_assign_targets;
mod python_await_prefix;
mod python_blank_string_contents;
mod python_bound_in_def;
mod python_bracket_depth;
mod python_conditional_arms;
mod python_def_statement;
mod python_def_statements;
mod python_dotted_name;
mod python_expr_open;
mod python_expr_scan;
mod python_expr_shape;
mod python_header_end;
mod python_identifier;
mod python_indent;
mod python_joined_value;
mod python_line_at;
mod python_string_close;
mod python_target_binds;
mod python_whole_call;
pub(crate) use python_assign_targets::python_assign_targets;
pub(crate) use python_await_prefix::PYTHON_AWAIT_PREFIX;
pub(crate) use python_blank_string_contents::python_blank_string_contents;
pub(crate) use python_bound_in_def::python_bound_in_def;
pub(crate) use python_bracket_depth::python_bracket_depth;
pub(crate) use python_conditional_arms::python_conditional_arms;
pub(crate) use python_def_statement::PythonDefStatement;
pub(crate) use python_def_statements::python_def_statements;
pub(crate) use python_dotted_name::PYTHON_DOTTED_NAME;
pub(crate) use python_expr_open::PythonExprOpen;
pub(crate) use python_expr_scan::python_expr_scan;
pub(crate) use python_expr_shape::python_expr_shape;
pub(crate) use python_header_end::PYTHON_HEADER_END;
pub(crate) use python_identifier::PYTHON_IDENTIFIER;
pub(crate) use python_indent::python_indent;
pub(crate) use python_joined_value::python_joined_value;
pub(crate) use python_line_at::python_line_at;
pub(crate) use python_string_close::python_string_close;
pub(crate) use python_target_binds::python_target_binds;
pub(crate) use python_whole_call::PYTHON_WHOLE_CALL;
#[cfg(test)]
mod python_expr_scan_tests;
#[cfg(test)]
mod python_expr_shape_tests;
#[cfg(test)]
mod python_conditional_arms_tests;
#[cfg(test)]
mod python_joined_value_tests;
#[cfg(test)]
mod python_blank_string_contents_tests;
#[cfg(test)]
mod python_assign_targets_tests;
#[cfg(test)]
mod python_def_statements_tests;
#[cfg(test)]
mod python_target_binds_tests;
#[cfg(test)]
mod python_bound_in_def_tests;
