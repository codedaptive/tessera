//! Python source read for the resolvers: a file at module scope, how the code around a dotted reference binds its
//! receiver, the imports in scope at a reference, and the module a function binds a name to with a local import.

pub mod module_scope;
pub mod receiver_binding;
pub mod text;
mod python_function_module_alias;
mod python_imports_in_scope;
pub use python_function_module_alias::python_function_module_alias;
pub use python_imports_in_scope::python_imports_in_scope;
#[cfg(test)]
mod python_function_module_alias_tests;
#[cfg(test)]
mod python_imports_in_scope_tests;
