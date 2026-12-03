//! Ruby's scope reading (fork `name-matcher.ts:8852-9107`, `31112-31134`): a class's mixins and ancestry read from
//! source and found by Ruby's constant lookup, the methods each ancestor declares, the class or module around a
//! reference, which of a class's instance and class method of one name a call reaches, the instance method a typed
//! value answers (fork `8977-8996`), and the exact-name filter that
//! keeps a bare call inside a class body to its class's ancestry (fork `14557`, `14589`).

mod is_ruby_bare_call;
mod is_ruby_method_in_scope;
mod is_ruby_namespace;
mod ruby_ancestor_method;
mod ruby_ancestry;
mod ruby_class_method_of;
mod ruby_constant_qn;
mod ruby_exact_name_filter;
mod ruby_file_scopes;
mod ruby_instance_method_of;
mod ruby_memo;
mod ruby_memo_clear;
mod ruby_method_kind;
mod ruby_methods_of;
mod ruby_methods_of_caller_kind;
mod ruby_methods_of_kind_first;
mod ruby_mixins;
mod ruby_mixins_of;
mod ruby_scope_at;
pub(crate) use is_ruby_bare_call::is_ruby_bare_call;
pub(crate) use ruby_ancestor_method::ruby_ancestor_method;
pub(crate) use ruby_constant_qn::ruby_constant_qn;
pub(crate) use ruby_exact_name_filter::ruby_exact_name_filter;
pub(crate) use ruby_instance_method_of::ruby_instance_method_of;
pub(crate) use ruby_memo::RubyMemo;
pub(crate) use ruby_method_kind::RubyMethodKind;
pub(crate) use ruby_methods_of_caller_kind::ruby_methods_of_caller_kind;
pub(crate) use ruby_methods_of_kind_first::ruby_methods_of_kind_first;
pub(crate) use ruby_scope_at::ruby_scope_at;
#[cfg(test)]
mod is_ruby_bare_call_tests;
#[cfg(test)]
mod is_ruby_method_in_scope_tests;
#[cfg(test)]
mod is_ruby_namespace_tests;
#[cfg(test)]
mod ruby_ancestor_method_tests;
#[cfg(test)]
mod ruby_ancestry_tests;
#[cfg(test)]
mod ruby_class_method_of_tests;
#[cfg(test)]
mod ruby_constant_qn_tests;
#[cfg(test)]
mod ruby_exact_name_filter_tests;
#[cfg(test)]
mod ruby_file_scopes_tests;
#[cfg(test)]
mod ruby_instance_method_of_tests;
#[cfg(test)]
mod ruby_memo_clear_tests;
#[cfg(test)]
mod ruby_methods_of_caller_kind_tests;
#[cfg(test)]
mod ruby_methods_of_kind_first_tests;
#[cfg(test)]
mod ruby_methods_of_tests;
#[cfg(test)]
mod ruby_mixins_of_tests;
#[cfg(test)]
mod ruby_scope_at_tests;
#[cfg(test)]
pub(super) mod ruby_fixture;
