//! What a bare Rust name or a path can mean where it is written (fork `name-matcher.ts`'s `isRustNameInScope`,
//! `matchRustUseBoundName`, `rustPathTarget` and `isRustNameFromStd`, with their helpers): the scope filter and gate of
//! every bare name's answer, the local or renamed item the scope binds a bare name to, the item a path names through
//! the modules, and whether a name came from the standard library.

mod declares_rust_variant;
mod is_in_enclosing_rust_impl;
mod is_in_rust_inline_module;
mod is_rust_assoc_binding;
mod is_rust_associated_item;
mod is_rust_generic_param;
mod is_rust_included_item;
mod is_rust_name_from_std;
mod is_rust_name_in_scope;
mod is_rust_prelude_name;
mod is_rust_trait_impl_method;
mod match_rust_use_bound_name;
mod parse_rust_impl_header;
mod rust_bound_in_scope;
mod rust_impl_header;
mod rust_impl_header_line;
mod rust_impl_line_at;
mod rust_line_path;
mod rust_local_use_path;
mod rust_path_item;
mod rust_path_target;
mod rust_pathed_in_scope;
mod rust_qualified_self;
mod rust_renamed_kinds;
mod rust_scoped_key;
mod rust_scopes_of;
mod rust_shadowing_local;
mod rust_trait_impl_header;
mod rust_type_member;
mod rust_typed_owner;
mod rust_variant_in_scope;
mod typed_owner;
pub(crate) use is_rust_name_from_std::is_rust_name_from_std;
pub(crate) use is_rust_name_in_scope::is_rust_name_in_scope;
pub(crate) use is_rust_trait_impl_method::is_rust_trait_impl_method;
pub(crate) use match_rust_use_bound_name::match_rust_use_bound_name;
pub(crate) use parse_rust_impl_header::parse_rust_impl_header;
pub(crate) use rust_impl_line_at::rust_impl_line_at;
pub(crate) use rust_path_target::rust_path_target;
pub(crate) use rust_scoped_key::rust_scoped_key;
pub(crate) use rust_scopes_of::rust_scopes_of;
pub(crate) use rust_trait_impl_header::rust_trait_impl_header;
#[cfg(test)]
mod declares_rust_variant_tests;
#[cfg(test)]
mod is_in_enclosing_rust_impl_tests;
#[cfg(test)]
mod is_in_rust_inline_module_tests;
#[cfg(test)]
mod is_rust_assoc_binding_tests;
#[cfg(test)]
mod is_rust_associated_item_tests;
#[cfg(test)]
mod is_rust_generic_param_tests;
#[cfg(test)]
mod is_rust_included_item_tests;
#[cfg(test)]
mod is_rust_name_from_std_tests;
#[cfg(test)]
mod is_rust_name_in_scope_tests;
#[cfg(test)]
mod is_rust_prelude_name_tests;
#[cfg(test)]
mod is_rust_trait_impl_method_tests;
#[cfg(test)]
mod match_rust_use_bound_name_tests;
#[cfg(test)]
mod parse_rust_impl_header_tests;
#[cfg(test)]
mod rust_bound_in_scope_tests;
#[cfg(test)]
mod rust_impl_header_line_tests;
#[cfg(test)]
mod rust_impl_line_at_tests;
#[cfg(test)]
mod rust_line_path_tests;
#[cfg(test)]
mod rust_local_use_path_tests;
#[cfg(test)]
mod rust_path_item_tests;
#[cfg(test)]
mod rust_path_target_tests;
#[cfg(test)]
mod rust_pathed_in_scope_tests;
#[cfg(test)]
mod rust_qualified_self_tests;
#[cfg(test)]
mod rust_renamed_kinds_tests;
#[cfg(test)]
mod rust_scoped_key_tests;
#[cfg(test)]
mod rust_scopes_of_tests;
#[cfg(test)]
mod rust_shadowing_local_tests;
#[cfg(test)]
mod rust_trait_impl_header_tests;
#[cfg(test)]
mod rust_type_member_tests;
#[cfg(test)]
mod rust_typed_owner_tests;
#[cfg(test)]
mod rust_variant_in_scope_tests;
