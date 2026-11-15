//! Rust-exclusive method lookup; shared receiver routing lives in `name_match`.

mod rust_type_method_fallback;
pub(crate) use rust_type_method_fallback::rust_type_method_fallback;
mod rust_alias_impl_methods;
mod rust_derived_trait_method;
mod rust_derived_type_names;
mod rust_has_body;
mod rust_method_owners;
mod rust_named_type_call;
#[cfg(test)]
mod rust_type_method_fallback_tests;
pub(crate) use rust_derived_trait_method::rust_derived_trait_method;
pub(crate) use rust_derived_type_names::rust_derived_type_names;
pub(crate) use rust_has_body::rust_has_body;
pub(crate) use rust_method_owners::rust_method_owners;
#[cfg(test)]
mod rust_derived_trait_method_tests;
#[cfg(test)]
mod rust_derived_type_names_tests;
#[cfg(test)]
mod rust_has_body_tests;
#[cfg(test)]
mod rust_method_owners_tests;
mod rust_trait_impl_call;
pub(crate) use rust_alias_impl_methods::rust_alias_impl_methods;
pub(crate) use rust_named_type_call::rust_named_type_call;
pub(crate) use rust_trait_impl_call::rust_trait_impl_call;
#[cfg(test)]
mod rust_alias_impl_methods_tests;
#[cfg(test)]
mod rust_named_type_call_tests;
#[cfg(test)]
mod rust_trait_impl_call_tests;
mod rust_wrapper_method;
pub(crate) use rust_wrapper_method::rust_wrapper_method;
mod is_rust_foreign_impl_callable;
mod is_rust_trait_callable;
mod match_rust_call;
mod rust_first_arg_is;
mod rust_methods_named;
mod rust_outside_type_call;
mod rust_owned_methods;
mod rust_pick_method;
mod rust_provided_method;
mod rust_specialized;
mod rust_through_wrapper;
mod rust_trait_implemented;
mod rust_trait_in_scope;
mod rust_trait_methods;
mod rust_trait_of;
mod rust_traits_method_call;
mod rust_typed_method_call;
#[cfg(test)]
mod rust_wrapper_method_tests;
pub(crate) use is_rust_foreign_impl_callable::is_rust_foreign_impl_callable;
pub(crate) use is_rust_trait_callable::is_rust_trait_callable;
pub(crate) use match_rust_call::match_rust_call;
pub(crate) use rust_first_arg_is::rust_first_arg_is;
pub(crate) use rust_methods_named::rust_methods_named;
pub(crate) use rust_outside_type_call::rust_outside_type_call;
pub(crate) use rust_owned_methods::rust_owned_methods;
pub(crate) use rust_pick_method::rust_pick_method;
pub(crate) use rust_provided_method::rust_provided_method;
pub(crate) use rust_specialized::rust_specialized;
pub(crate) use rust_through_wrapper::rust_through_wrapper;
pub(crate) use rust_trait_implemented::rust_trait_implemented;
pub(crate) use rust_trait_in_scope::rust_trait_in_scope;
pub(crate) use rust_trait_methods::rust_trait_methods;
pub(crate) use rust_trait_of::rust_trait_of;
pub(crate) use rust_traits_method_call::rust_traits_method_call;
pub(crate) use rust_typed_method_call::rust_typed_method_call;
#[cfg(test)]
mod is_rust_foreign_impl_callable_tests;
#[cfg(test)]
mod is_rust_trait_callable_tests;
#[cfg(test)]
mod match_rust_call_tests;
#[cfg(test)]
mod rust_first_arg_is_tests;
#[cfg(test)]
mod rust_methods_named_tests;
#[cfg(test)]
mod rust_outside_type_call_tests;
#[cfg(test)]
mod rust_owned_methods_tests;
#[cfg(test)]
mod rust_pick_method_tests;
#[cfg(test)]
mod rust_provided_method_tests;
#[cfg(test)]
mod rust_specialized_tests;
#[cfg(test)]
mod rust_through_wrapper_tests;
#[cfg(test)]
mod rust_trait_implemented_tests;
#[cfg(test)]
mod rust_trait_in_scope_tests;
#[cfg(test)]
mod rust_trait_methods_tests;
#[cfg(test)]
mod rust_trait_of_tests;
#[cfg(test)]
mod rust_traits_method_call_tests;
#[cfg(test)]
mod rust_typed_method_call_tests;
