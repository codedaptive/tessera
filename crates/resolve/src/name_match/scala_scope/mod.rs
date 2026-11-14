//! Scala's exact-name candidate filter: which members a bare Scala call can reach (fork `name-matcher.ts:14578`,
//! `isScalaMemberInScope` 7677-7728): a chain link's receiver, a locally bound name, and the members the site's
//! imports, enclosing types and their supertypes bring into scope.

mod is_scala_extension_method;
mod scala_anonymous_bases;
mod scala_chain_admits;
mod scala_enclosing_types;
mod scala_exact_name_filter;
mod scala_imported_supertypes;
mod scala_imports;
mod scala_imports_read;
mod scala_local_binder;
mod scala_member_kinds;
mod scala_name_at;
mod scala_package_clauses;
mod scala_package_objects;
mod scala_receiver_name;
mod scala_shape;
mod scala_shape_read;
mod scala_site;
mod scala_site_admits;
mod scala_site_admits_bare;
mod scala_site_new;
mod scala_supertypes_of;
mod scala_type_holder;
mod scala_type_kinds;
pub(crate) use scala_exact_name_filter::scala_exact_name_filter;
#[cfg(test)]
mod is_scala_extension_method_tests;
#[cfg(test)]
mod scala_anonymous_bases_tests;
#[cfg(test)]
mod scala_chain_admits_tests;
#[cfg(test)]
mod scala_enclosing_types_tests;
#[cfg(test)]
mod scala_exact_name_filter_tests;
#[cfg(test)]
mod scala_imported_supertypes_tests;
#[cfg(test)]
mod scala_imports_read_tests;
#[cfg(test)]
mod scala_local_binder_tests;
#[cfg(test)]
mod scala_name_at_tests;
#[cfg(test)]
mod scala_package_clauses_tests;
#[cfg(test)]
mod scala_package_objects_tests;
#[cfg(test)]
mod scala_receiver_name_tests;
#[cfg(test)]
mod scala_shape_read_tests;
#[cfg(test)]
mod scala_site_admits_bare_tests;
#[cfg(test)]
mod scala_site_admits_tests;
#[cfg(test)]
mod scala_site_new_tests;
#[cfg(test)]
mod scala_supertypes_of_tests;
#[cfg(test)]
mod scala_type_holder_tests;
