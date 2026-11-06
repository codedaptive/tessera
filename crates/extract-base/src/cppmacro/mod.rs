//! extract-base's modules from the extract lane.

pub mod methods;
pub mod scopes;
pub mod text;
pub(crate) use methods::strip_cpp_template_args;
pub(crate) use scopes::scan_cpp_brace_scopes;
pub(crate) use scopes::CppBraceScopes;
pub(crate) use scopes::NestedIntervals;
