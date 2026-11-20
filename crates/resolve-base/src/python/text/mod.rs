//! Text scanning of Python source, the fork's way: string literals, brackets, identifiers and assignment targets.

mod python_assign_targets;
mod python_blank_string_contents;
mod python_bracket_depth;
mod python_identifier;
mod python_string_close;
mod python_target_binds;
pub use python_assign_targets::python_assign_targets;
pub use python_blank_string_contents::python_blank_string_contents;
pub use python_bracket_depth::python_bracket_depth;
pub use python_identifier::PYTHON_IDENTIFIER;
pub use python_string_close::python_string_close;
pub use python_target_binds::python_target_binds;
#[cfg(test)]
mod python_assign_targets_tests;
#[cfg(test)]
mod python_blank_string_contents_tests;
#[cfg(test)]
mod python_target_binds_tests;
