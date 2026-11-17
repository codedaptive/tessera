//! Python-specific resolution: class members, `self`/`cls` member function references, pytest fixtures, and a file
//! read at module scope (module globals and the modules it imports from outside the project).

pub(crate) mod class_members;
pub(crate) mod fixtures;
pub(crate) mod module_scope;
mod match_python_member_function_ref;
pub(crate) use match_python_member_function_ref::match_python_member_function_ref;
#[cfg(test)]
mod match_python_member_function_ref_tests;
