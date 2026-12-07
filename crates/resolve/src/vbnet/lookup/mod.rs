//! Which project types a VB.NET type name means where it is written, and what they inherit (fork vbnet-receivers.ts).


mod vb_ancestor;
mod vb_ancestry;
mod vb_base_type_names_around;
mod vb_ends_with;
mod vb_hierarchy;
mod vb_import_aliases;
mod vb_module_member_in;
mod vb_owners_of;
mod vb_read_type_kinds;
mod vb_supertypes_of;
mod vb_type_parameters_of;
mod vb_types_in_namespace;
mod vb_types_named;
mod vb_types_named_at;
mod vb_unalias;
pub(crate) use vb_ancestor::VbAncestor;
pub(crate) use vb_ancestry::vb_ancestry;
pub(crate) use vb_base_type_names_around::vb_base_type_names_around;
pub(crate) use vb_ends_with::vb_ends_with;
pub(crate) use vb_hierarchy::vb_hierarchy;
pub(crate) use vb_import_aliases::vb_import_aliases;
pub(crate) use vb_module_member_in::vb_module_member_in;
pub(crate) use vb_owners_of::vb_owners_of;
pub(crate) use vb_read_type_kinds::VB_READ_TYPE_KINDS;
pub(crate) use vb_supertypes_of::vb_supertypes_of;
pub(crate) use vb_type_parameters_of::vb_type_parameters_of;
pub(crate) use vb_types_in_namespace::vb_types_in_namespace;
pub(crate) use vb_types_named::VbTypesNamed;
pub(crate) use vb_types_named_at::vb_types_named_at;
pub(crate) use vb_unalias::vb_unalias;
#[cfg(test)]
mod vb_ancestry_tests;
#[cfg(test)]
mod vb_base_type_names_around_tests;
#[cfg(test)]
mod vb_ends_with_tests;
#[cfg(test)]
mod vb_hierarchy_tests;
#[cfg(test)]
mod vb_import_aliases_tests;
#[cfg(test)]
mod vb_module_member_in_tests;
#[cfg(test)]
mod vb_owners_of_tests;
#[cfg(test)]
mod vb_read_type_kinds_tests;
#[cfg(test)]
mod vb_supertypes_of_tests;
#[cfg(test)]
mod vb_type_parameters_of_tests;
#[cfg(test)]
mod vb_types_in_namespace_tests;
#[cfg(test)]
mod vb_types_named_at_tests;
#[cfg(test)]
mod vb_unalias_tests;
