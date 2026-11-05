//! The fork's `languages/cpp-macro-methods.ts`: C++ methods a file's own function-like macros define, minted where
//! the file invokes them.

mod append_cpp_macro_methods;
mod compose_qualified_name;
mod cpp_macro_methods;
mod heads;
mod lex;
mod macro_method_id;
mod macros;

pub(crate) use append_cpp_macro_methods::append_cpp_macro_methods;
pub(crate) use heads::{normalize_cpp_return_type, strip_cpp_template_args};
pub(crate) use compose_qualified_name::compose_qualified_name;
pub(crate) use cpp_macro_methods::cpp_macro_methods;
pub(crate) use macro_method_id::macro_method_id;

#[cfg(test)]
mod append_cpp_macro_methods_tests;
#[cfg(test)]
mod compose_qualified_name_tests;
#[cfg(test)]
mod cpp_macro_methods_tests;
#[cfg(test)]
mod macro_method_id_tests;
