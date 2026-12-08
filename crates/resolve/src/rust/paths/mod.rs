//! Rust use paths, impl identity and associated function calls.

mod rust_outside_path_type;
mod rust_type_path_blocked;
pub(crate) use rust_outside_path_type::rust_outside_path_type;
pub(crate) use rust_type_path_blocked::rust_type_path_blocked;
mod rust_module_path;
#[cfg(test)]
mod rust_outside_path_type_tests;
#[cfg(test)]
mod rust_type_path_blocked_tests;
pub(crate) use rust_module_path::rust_module_path;
mod match_rust_trait_path;
#[cfg(test)]
mod rust_module_path_tests;
pub(crate) use match_rust_trait_path::match_rust_trait_path;
mod is_rust_path_call_reachable;
mod match_rust_self_path;
#[cfg(test)]
mod match_rust_trait_path_tests;
mod match_rust_type_path_method;
mod rust_impl_self_items;
mod rust_use_binding;
mod rust_use_bindings;
mod rust_use_path;
mod rust_walked_items;
pub(crate) use is_rust_path_call_reachable::is_rust_path_call_reachable;
pub(crate) use match_rust_self_path::match_rust_self_path;
pub(crate) use match_rust_type_path_method::match_rust_type_path_method;
pub(crate) use rust_impl_self_items::rust_impl_self_items;
pub(crate) use rust_use_binding::RustUseBinding;
pub(crate) use rust_use_path::rust_use_path;
pub(crate) use rust_walked_items::rust_walked_items;
#[cfg(test)]
mod is_rust_path_call_reachable_tests;
#[cfg(test)]
mod match_rust_self_path_tests;
#[cfg(test)]
mod match_rust_type_path_method_tests;
#[cfg(test)]
mod rust_impl_self_items_tests;
#[cfg(test)]
mod rust_use_binding_tests;
#[cfg(test)]
mod rust_use_bindings_tests;
#[cfg(test)]
mod rust_use_path_tests;
#[cfg(test)]
mod rust_walked_items_tests;
