//! Text scanning for the attribute-type reader: Python expressions, definitions and statements, the fork's way. The
//! string, bracket, identifier, assignment-target, line, indent and `def`-statement scans are
//! `resolve_base::python::text`.

mod python_await_prefix;
mod python_bound_in_def;
mod python_conditional_arms;
mod python_dotted_name;
mod python_expr_open;
mod python_expr_scan;
mod python_expr_shape;
mod python_joined_value;
mod python_whole_call;
pub(crate) use python_await_prefix::PYTHON_AWAIT_PREFIX;
pub(crate) use python_bound_in_def::python_bound_in_def;
pub(crate) use python_conditional_arms::python_conditional_arms;
pub(crate) use python_dotted_name::PYTHON_DOTTED_NAME;
pub(crate) use python_expr_open::PythonExprOpen;
pub(crate) use python_expr_scan::python_expr_scan;
pub(crate) use python_expr_shape::python_expr_shape;
pub(crate) use python_joined_value::python_joined_value;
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
mod python_bound_in_def_tests;
