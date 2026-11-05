//! C++ macro-defined methods (`cpp-macro-methods.ts`) and brace scopes (`cpp-brace-scopes.ts`) used by the
//! extractor and macro pass. UTF-16 offsets throughout, as in the fork.

mod methods;
mod scopes;
mod text;

pub(crate) use methods::append_cpp_macro_methods;
pub(crate) use methods::{normalize_cpp_return_type, strip_cpp_template_args};
pub(crate) use scopes::{scan_cpp_brace_scopes, CppBraceScopes, NestedIntervals};
