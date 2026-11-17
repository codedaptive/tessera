//! The driver's built-in filter for dotted Python calls: the built-in type and method names, and whether a call is
//! dropped as the runtime's.

mod is_python_built_in_dropped_call;
mod python_built_in_methods;
mod python_built_in_types;
pub(crate) use is_python_built_in_dropped_call::is_python_built_in_dropped_call;
pub(crate) use python_built_in_methods::PYTHON_BUILT_IN_METHODS;
pub(crate) use python_built_in_types::PYTHON_BUILT_IN_TYPES;
#[cfg(test)]
mod is_python_built_in_dropped_call_tests;
#[cfg(test)]
mod python_built_in_methods_tests;
#[cfg(test)]
mod python_built_in_types_tests;
