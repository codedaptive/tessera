//! A file's own function-like macros and where its code invokes them (the fork's `cppCodeScan`,
//! `cppMacroDirectives`, `cppMacroInvocations`, `liveMacro` and `expandCppMacro`), and the quick test that a file
//! may define a method with one.

mod cpp_code_scan;
mod cpp_macro;
mod cpp_macro_directives;
mod cpp_macro_invocations;
mod expand_cpp_macro;
mod live_macro;
mod macro_call;
mod may_define_cpp_macro_methods;
mod without_comments;
mod without_line_comment;

pub(crate) use cpp_code_scan::cpp_code_scan;
pub(crate) use cpp_macro::CppMacro;
pub(crate) use cpp_macro_directives::cpp_macro_directives;
pub(crate) use cpp_macro_invocations::cpp_macro_invocations;
pub(crate) use expand_cpp_macro::expand_cpp_macro;
pub(crate) use live_macro::live_macro;
pub(crate) use macro_call::MacroCall;
pub(crate) use may_define_cpp_macro_methods::may_define_cpp_macro_methods;
pub(crate) use without_comments::without_comments;
pub(crate) use without_line_comment::without_line_comment;

#[cfg(test)]
mod cpp_code_scan_tests;
#[cfg(test)]
mod cpp_macro_directives_tests;
#[cfg(test)]
mod cpp_macro_tests;
#[cfg(test)]
mod cpp_macro_invocations_tests;
#[cfg(test)]
mod expand_cpp_macro_tests;
#[cfg(test)]
mod live_macro_tests;
#[cfg(test)]
mod macro_call_tests;
#[cfg(test)]
mod may_define_cpp_macro_methods_tests;
#[cfg(test)]
mod without_comments_tests;
#[cfg(test)]
mod without_line_comment_tests;
