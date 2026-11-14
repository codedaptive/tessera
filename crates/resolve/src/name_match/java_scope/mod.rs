//! Java's exact-name candidate filter: which methods a bare Java call can reach (fork `name-matcher.ts:14591`).

mod is_java_type_kind;
mod java_exact_name_filter;
mod java_scope_names;
mod java_static_import_owners;
mod java_supertypes_of;
pub(crate) use java_exact_name_filter::java_exact_name_filter;
#[cfg(test)]
mod is_java_type_kind_tests;
#[cfg(test)]
mod java_exact_name_filter_tests;
#[cfg(test)]
mod java_scope_names_tests;
#[cfg(test)]
mod java_static_import_owners_tests;
#[cfg(test)]
mod java_supertypes_of_tests;
