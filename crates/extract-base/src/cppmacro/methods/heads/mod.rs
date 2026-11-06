//! extract-base's modules from the extract lane.

pub mod strip_cpp_template_args;
pub use strip_cpp_template_args::strip_cpp_template_args;
#[cfg(test)]
mod strip_cpp_template_args_tests;
