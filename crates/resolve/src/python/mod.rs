//! Python-specific resolution: class members and `self`/`cls` member function references.

pub(crate) mod class_members;
pub(crate) mod fixtures;
pub(crate) mod module_scope;
mod match_python_member_function_ref;
pub(crate) use match_python_member_function_ref::match_python_member_function_ref;
#[cfg(test)]
mod match_python_member_function_ref_tests;
