//! The fork's `languages/cpp-brace-scopes.ts`: a C++ file's braces and namespaces read from its text, which the
//! macro-method pass uses to place an invocation (the kernel keeps its own copy for its walker, private to it).

mod cpp_brace_scopes;
mod cpp_brace_scopes_at_namespace_scope;
mod cpp_brace_scopes_close_of;
mod cpp_brace_scopes_namespaces_at;
mod cpp_brace_scopes_new;
mod cpp_brace_scopes_position_of;
mod directive_end;
mod is_scan_blank;
mod namespace_head;
mod nested_intervals;
mod nested_intervals_add;
mod nested_intervals_at;
mod nested_intervals_innermost;
mod nested_intervals_new;
mod number_end;
mod quoted_end;
mod scan_cpp_brace_scopes;
mod scope_paren_end;
mod scope_word_end;
mod skip_scope_blank;

pub(crate) use cpp_brace_scopes::CppBraceScopes;
pub(crate) use directive_end::directive_end;
pub(crate) use is_scan_blank::is_scan_blank;
pub(crate) use namespace_head::namespace_head;
pub(crate) use nested_intervals::NestedIntervals;
pub(crate) use number_end::number_end;
pub(crate) use quoted_end::quoted_end;
pub(crate) use scan_cpp_brace_scopes::scan_cpp_brace_scopes;
pub(crate) use scope_paren_end::scope_paren_end;
pub(crate) use scope_word_end::scope_word_end;
pub(crate) use skip_scope_blank::skip_scope_blank;

#[cfg(test)]
mod cpp_brace_scopes_at_namespace_scope_tests;
#[cfg(test)]
mod cpp_brace_scopes_close_of_tests;
#[cfg(test)]
mod cpp_brace_scopes_namespaces_at_tests;
#[cfg(test)]
mod cpp_brace_scopes_new_tests;
#[cfg(test)]
mod cpp_brace_scopes_position_of_tests;
#[cfg(test)]
mod cpp_brace_scopes_tests;
#[cfg(test)]
mod directive_end_tests;
#[cfg(test)]
mod is_scan_blank_tests;
#[cfg(test)]
mod namespace_head_tests;
#[cfg(test)]
mod nested_intervals_add_tests;
#[cfg(test)]
mod nested_intervals_at_tests;
#[cfg(test)]
mod nested_intervals_innermost_tests;
#[cfg(test)]
mod nested_intervals_new_tests;
#[cfg(test)]
mod nested_intervals_tests;
#[cfg(test)]
mod number_end_tests;
#[cfg(test)]
mod quoted_end_tests;
#[cfg(test)]
mod scan_cpp_brace_scopes_tests;
#[cfg(test)]
mod scope_paren_end_tests;
#[cfg(test)]
mod scope_word_end_tests;
#[cfg(test)]
mod skip_scope_blank_tests;
