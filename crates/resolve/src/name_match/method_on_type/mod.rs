//! resolve's modules from the resolve lane.

mod resolve_method_on_type;
mod rust_inherent_methods;
mod supertype_names;
pub(crate) use resolve_method_on_type::resolve_method_on_type;
#[cfg(test)]
mod resolve_method_on_type_tests;
#[cfg(test)]
mod rust_inherent_methods_tests;
#[cfg(test)]
mod supertype_names_tests;
