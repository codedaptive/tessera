//! What the fork does for C++ after the extractor: the methods a file's own macros define (`cpp-macro-methods.ts`),
//! placed by the file's braces (`cpp-brace-scopes.ts`). UTF-16 offsets throughout, as in the fork.

mod methods;
mod scopes;
mod text;

pub(crate) use methods::append_cpp_macro_methods;
