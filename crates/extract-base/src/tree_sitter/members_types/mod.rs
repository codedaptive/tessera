//! Member metadata, native type positions and alias contracts.

mod c_alias_type_names;
mod c_class_like_specifiers;
pub use c_class_like_specifiers::C_CLASS_LIKE_SPECIFIERS;
mod c_member_type_names;
mod c_type_name;
mod collect_c_type_names;
mod collect_declarator_type_names;
mod emit_type_ref;
mod extract_c_member_type_refs;
mod inner_declarator;
mod is_unnamed_member_type;
mod push_c_type_refs;
mod extract_csharp_primary_ctor_param_refs;
mod extract_csharp_type_refs;
mod extract_dart_type_refs;
mod extract_dart_alias_refs;
mod dart_type_alias_name;
pub(crate) use dart_type_alias_name::dart_type_alias_name;
mod extract_field;
mod extract_go_interface_methods;
mod extract_go_struct_field_refs;
mod extract_go_type_refs;
mod extract_php_type_refs;
mod extract_property;
mod extract_resolved_alias;
mod extract_target_typed_new;
mod extract_ts_tuple_contract_names;
mod extract_ts_type_alias_members;
mod extract_type_alias;
mod extract_type_annotations_for;
mod extract_type_refs_from_subtree_for;
mod is_builtin_type;
pub(crate) use is_builtin_type::is_builtin_type;
mod property_bodies;
mod walk_csharp_type_position;
mod walk_php_type_position;
#[cfg(test)]
pub(crate) mod native_fixture;
#[cfg(test)]
pub(crate) mod observe;
#[cfg(test)]
pub(crate) mod sibling_test_support;
#[cfg(test)]
mod emit_type_ref_tests;
#[cfg(test)]
mod extract_csharp_primary_ctor_param_refs_tests;
#[cfg(test)]
mod extract_csharp_type_refs_tests;
#[cfg(test)]
mod extract_dart_alias_refs_tests;
#[cfg(test)]
mod dart_type_alias_name_tests;
#[cfg(test)]
mod extract_dart_type_refs_tests;
#[cfg(test)]
mod extract_field_tests;
#[cfg(test)]
mod extract_go_interface_methods_tests;
#[cfg(test)]
mod extract_go_struct_field_refs_tests;
#[cfg(test)]
mod extract_go_type_refs_tests;
#[cfg(test)]
mod extract_php_type_refs_tests;
#[cfg(test)]
mod extract_property_tests;
#[cfg(test)]
mod extract_resolved_alias_tests;
#[cfg(test)]
mod extract_target_typed_new_tests;
#[cfg(test)]
mod extract_ts_tuple_contract_names_tests;
#[cfg(test)]
mod extract_ts_type_alias_members_tests;
#[cfg(test)]
mod extract_type_alias_tests;
#[cfg(test)]
mod extract_type_annotations_for_tests;
#[cfg(test)]
mod extract_type_refs_from_subtree_for_tests;
#[cfg(test)]
mod property_bodies_tests;
#[cfg(test)]
mod walk_csharp_type_position_tests;
#[cfg(test)]
mod walk_php_type_position_tests;
#[cfg(test)]
mod is_builtin_type_tests;
#[cfg(test)]
mod c_alias_type_names_tests;
#[cfg(test)]
mod c_member_type_names_tests;
#[cfg(test)]
mod collect_c_type_names_tests;
#[cfg(test)]
mod collect_declarator_type_names_tests;
#[cfg(test)]
mod inner_declarator_tests;
#[cfg(test)]
mod is_unnamed_member_type_tests;
#[cfg(test)]
mod c_class_like_specifiers_tests;
#[cfg(test)]
mod c_type_name_tests;
#[cfg(test)]
mod extract_c_member_type_refs_tests;
#[cfg(test)]
mod push_c_type_refs_tests;
